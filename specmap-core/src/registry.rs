use crate::types::RegistrySnapshot;
use regex::Regex;
use std::collections::BTreeSet;
use std::sync::LazyLock;

pub const STRUCTURE: &str = "";

static LEADING_CONSTANT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([A-Z][A-Z0-9_]*)\b").unwrap());
static SYMBOL_VALUE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"=\s*:([A-Za-z_][A-Za-z0-9_]*[?!]?)").unwrap());
static STRING_VALUE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"=\s*(?:'([^'"]+)'|"([^'"]+)")"#).unwrap());
static MAGIC_COMMENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)^#\s*-?\*?-?\s*(frozen_string_literal|encoding|coding|warn_indent|shareable_constant_value)\s*:",
    )
    .unwrap()
});
static OPENS_COLLECTION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"=\s*(\[|\{|%[iwIW][\[({]|Set\[)\s*(#.*)?$").unwrap());
static NAMESPACE_LINE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:module|class)\s+(?:[A-Z]\w*::)*([A-Z]\w*)").unwrap());

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RegistryChange {
    pub structural: bool,
    pub constants: Vec<String>,
    pub containers: Vec<String>,
    pub values: Vec<String>,
    pub namespace: Option<String>,
}

pub fn parse_registry(source: &str) -> RegistrySnapshot {
    let mut snapshot = RegistrySnapshot::new();
    for raw in source.split('\n') {
        let line = raw.trim();
        if line.is_empty() || (line.starts_with('#') && !MAGIC_COMMENT.is_match(line)) {
            continue;
        }
        let key = LEADING_CONSTANT
            .captures(line)
            .map(|captures| captures[1].to_string())
            .unwrap_or_else(|| STRUCTURE.to_string());
        snapshot.entry(key).or_default().push(line.to_string());
    }
    snapshot
}

fn same_lines(a: Option<&Vec<String>>, b: Option<&Vec<String>>) -> bool {
    let mut left = a.cloned().unwrap_or_default();
    let mut right = b.cloned().unwrap_or_default();
    left.sort();
    right.sort();
    left == right
}

fn values_in(lines: &[String]) -> Vec<String> {
    lines
        .iter()
        .flat_map(|line| {
            let symbol = SYMBOL_VALUE
                .captures(line)
                .map(|captures| captures[1].to_string());
            let text = STRING_VALUE.captures(line).and_then(|captures| {
                captures
                    .get(1)
                    .or_else(|| captures.get(2))
                    .map(|found| found.as_str().to_string())
            });
            [symbol, text].into_iter().flatten()
        })
        .collect()
}

fn namespace_of(snapshot: &RegistrySnapshot) -> Option<String> {
    snapshot
        .get(STRUCTURE)
        .into_iter()
        .flatten()
        .filter_map(|line| NAMESPACE_LINE.captures(line).map(|c| c[1].to_string()))
        .next_back()
}

fn collections(snapshot: &RegistrySnapshot) -> Vec<String> {
    snapshot
        .iter()
        .filter(|(key, lines)| {
            key.as_str() != STRUCTURE && lines.iter().any(|line| OPENS_COLLECTION.is_match(line))
        })
        .map(|(key, _)| key.clone())
        .collect()
}

pub fn diff_registry(before: &RegistrySnapshot, after: &RegistrySnapshot) -> RegistryChange {
    let keys: BTreeSet<&String> = before.keys().chain(after.keys()).collect();
    let changed: Vec<&String> = keys
        .into_iter()
        .filter(|key| !same_lines(before.get(*key), after.get(*key)))
        .collect();
    if changed.iter().any(|key| key.as_str() == STRUCTURE) {
        return RegistryChange {
            structural: true,
            ..RegistryChange::default()
        };
    }
    if changed.is_empty() {
        return RegistryChange::default();
    }
    let containers: Vec<String> = collections(before)
        .into_iter()
        .chain(collections(after))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let constants: Vec<String> = changed
        .iter()
        .filter(|key| !containers.contains(**key))
        .map(|key| (*key).clone())
        .collect();
    let values: Vec<String> = changed
        .iter()
        .flat_map(|key| {
            let mut lines = before.get(*key).cloned().unwrap_or_default();
            lines.extend(after.get(*key).cloned().unwrap_or_default());
            values_in(&lines)
        })
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    RegistryChange {
        structural: false,
        constants,
        containers,
        values,
        namespace: namespace_of(after),
    }
}

pub type Mentions = Box<dyn Fn(&str) -> bool>;

fn alternatives(names: &[String]) -> String {
    names
        .iter()
        .map(|name| regex::escape(name))
        .collect::<Vec<_>>()
        .join("|")
}

pub fn mention_matcher(change: &RegistryChange) -> Option<Mentions> {
    let leaves: Vec<String> = change
        .constants
        .iter()
        .map(|name| format!(r"\b{}\b", regex::escape(name)))
        .chain(
            change
                .values
                .iter()
                .map(|value| format!(r#"[:'"]{}(?:[^A-Za-z0-9_]|$)"#, regex::escape(value))),
        )
        .collect();
    let leaf = (!leaves.is_empty()).then(|| Regex::new(&leaves.join("|")).unwrap());
    let container = (!change.containers.is_empty())
        .then(|| Regex::new(&format!(r"\b(?:{})\b", alternatives(&change.containers))).unwrap());
    match (leaf, container) {
        (None, None) => None,
        (Some(leaf), None) => Some(Box::new(move |text| leaf.is_match(text))),
        (leaf, Some(container)) => match &change.namespace {
            None => Some(Box::new(move |text| {
                leaf.as_ref().is_some_and(|leaf| leaf.is_match(text)) || container.is_match(text)
            })),
            Some(namespace) => {
                let ns = regex::escape(namespace);
                let qualified = Regex::new(&format!(
                    r"\b{ns}::(?:{})\b",
                    alternatives(&change.containers)
                ))
                .unwrap();
                let reopens =
                    Regex::new(&format!(r"(?m)^\s*(?:module|class)\s+(?:\w+::)*{ns}\b")).unwrap();
                Some(Box::new(move |text| {
                    leaf.as_ref().is_some_and(|leaf| leaf.is_match(text))
                        || qualified.is_match(text)
                        || (reopens.is_match(text) && container.is_match(text))
                }))
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn registry(flags: &[&str], descriptions: &[&str]) -> String {
        let indent = |lines: &[&str]| {
            lines
                .iter()
                .map(|line| format!("    {line}"))
                .collect::<Vec<_>>()
                .join("\n")
        };
        format!(
            "# frozen_string_literal: true\n\nmodule ReleaseFlags\n  # The flags the app knows about\n  VALUES = [\n{}\n  ].freeze\n\n  DESCRIPTIONS = {{\n{}\n  }}.freeze\nend\n",
            indent(flags),
            indent(descriptions)
        )
    }

    fn before() -> String {
        registry(
            &[
                "WEEKLY_DIGEST_V2 = :weekly_digest_v2,",
                "BULK_INVITES = :bulk_invites,",
            ],
            &[
                "WEEKLY_DIGEST_V2 => 'New weekly digest layout',",
                "BULK_INVITES => 'Invite many members',",
            ],
        )
    }

    fn diff(after: &str) -> RegistryChange {
        diff_registry(&parse_registry(&before()), &parse_registry(after))
    }

    fn names(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn reports_an_added_constant_its_value_and_the_collections_that_hold_it() {
        let change = diff(&registry(
            &[
                "WEEKLY_DIGEST_V2 = :weekly_digest_v2,",
                "BULK_INVITES = :bulk_invites,",
                "DARK_MODE = :dark_mode,",
            ],
            &[
                "WEEKLY_DIGEST_V2 => 'New weekly digest layout',",
                "BULK_INVITES => 'Invite many members',",
                "DARK_MODE => 'Dark theme',",
            ],
        ));
        assert_eq!(
            change,
            RegistryChange {
                structural: false,
                constants: names(&["DARK_MODE"]),
                containers: names(&["DESCRIPTIONS", "VALUES"]),
                values: names(&["dark_mode"]),
                namespace: Some("ReleaseFlags".to_string()),
            }
        );
    }

    #[test]
    fn reports_the_changed_constant() {
        let change = diff(&before().replace(":bulk_invites", ":mass_invites"));
        assert!(change.constants.contains(&"BULK_INVITES".to_string()));
    }

    #[test]
    fn reports_the_old_and_the_new_value_of_a_changed_constant() {
        let change = diff(&before().replace(":bulk_invites", ":mass_invites"));
        assert_eq!(change.values, names(&["bulk_invites", "mass_invites"]));
    }

    #[test]
    fn reports_a_removed_constant() {
        let change = diff(&registry(
            &["WEEKLY_DIGEST_V2 = :weekly_digest_v2,"],
            &["WEEKLY_DIGEST_V2 => 'New weekly digest layout',"],
        ));
        assert!(change.constants.contains(&"BULK_INVITES".to_string()));
    }

    #[test]
    fn a_removed_constant_is_not_structural() {
        let change = diff(&registry(
            &["WEEKLY_DIGEST_V2 = :weekly_digest_v2,"],
            &["WEEKLY_DIGEST_V2 => 'New weekly digest layout',"],
        ));
        assert!(!change.structural);
    }

    #[test]
    fn treats_a_new_line_that_does_not_start_with_a_constant_as_structural() {
        let change = diff(&before().replace("end\n", "  def self.all = VALUES\nend\n"));
        assert!(change.structural);
    }

    #[test]
    fn treats_a_changed_closing_line_as_structural() {
        assert!(diff(&before().replace("].freeze", "]")).structural);
    }

    #[test]
    fn treats_a_magic_comment_as_structural() {
        let change = diff(&before().replace(
            "frozen_string_literal: true",
            "frozen_string_literal: false",
        ));
        assert!(change.structural);
    }

    #[test]
    fn ignores_other_comments() {
        let change = diff(&before().replace("The flags the app knows about", "Every flag"));
        assert_eq!(change, RegistryChange::default());
    }

    #[test]
    fn ignores_reordered_lines_and_indentation() {
        let reordered = registry(
            &[
                "BULK_INVITES = :bulk_invites,",
                "WEEKLY_DIGEST_V2 = :weekly_digest_v2,",
            ],
            &[
                "BULK_INVITES => 'Invite many members',",
                "WEEKLY_DIGEST_V2 => 'New weekly digest layout',",
            ],
        );
        assert!(diff(&reordered).constants.is_empty());
    }

    fn bulk_invites_change() -> RegistryChange {
        RegistryChange {
            structural: false,
            constants: names(&["BULK_INVITES"]),
            containers: names(&["DESCRIPTIONS", "VALUES"]),
            values: names(&["bulk_invites"]),
            namespace: Some("ReleaseFlags".to_string()),
        }
    }

    fn bulk_invites_mentions() -> Mentions {
        mention_matcher(&bulk_invites_change()).unwrap()
    }

    #[test]
    fn matches_the_qualified_constant() {
        assert!(bulk_invites_mentions()(
            "Flipper.enabled?(ReleaseFlags::BULK_INVITES)"
        ));
    }

    #[test]
    fn matches_the_unqualified_constant() {
        assert!(bulk_invites_mentions()("enabled.include?(BULK_INVITES)"));
    }

    #[test]
    fn matches_the_value_as_a_symbol() {
        assert!(bulk_invites_mentions()("Flipper.enabled?(:bulk_invites)"));
    }

    #[test]
    fn matches_the_value_as_a_string() {
        assert!(bulk_invites_mentions()("flag = \"bulk_invites\""));
    }

    #[test]
    fn does_not_match_a_longer_constant_name() {
        assert!(!bulk_invites_mentions()("BULK_INVITES_V2"));
    }

    #[test]
    fn does_not_match_a_longer_symbol() {
        assert!(!bulk_invites_mentions()(":bulk_invites_v2"));
    }

    #[test]
    fn matches_a_collection_through_the_registry_namespace() {
        assert!(bulk_invites_mentions()(
            "ReleaseFlags::VALUES.each { |flag| check(flag) }"
        ));
    }

    #[test]
    fn matches_a_collection_through_a_nested_registry_namespace() {
        assert!(bulk_invites_mentions()(
            "Admin::ReleaseFlags::DESCRIPTIONS.fetch(flag)"
        ));
    }

    #[test]
    fn matches_a_collection_inside_the_reopened_registry_namespace() {
        assert!(bulk_invites_mentions()(
            "module ReleaseFlags\n  def self.all = VALUES\nend"
        ));
    }

    #[test]
    fn does_not_match_a_collection_of_the_same_name_in_another_class() {
        assert!(!bulk_invites_mentions()(
            "class Plan\n  VALUES = %w[free pro].freeze\nend"
        ));
    }

    #[test]
    fn does_not_match_a_qualified_collection_of_another_namespace() {
        assert!(!bulk_invites_mentions()("Plan::VALUES.include?(tier)"));
    }

    #[test]
    fn matches_a_collection_by_name_alone_when_the_registry_has_no_namespace() {
        let change = RegistryChange {
            namespace: None,
            ..bulk_invites_change()
        };
        assert!(mention_matcher(&change).unwrap()("Plan::VALUES"));
    }

    #[test]
    fn has_no_matcher_when_nothing_changed() {
        assert!(mention_matcher(&RegistryChange::default()).is_none());
    }
}
