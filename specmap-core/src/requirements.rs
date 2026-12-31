use regex::Regex;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

static HEADING_PATTERN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^### (FR\d+)\b").unwrap());
static ID_PATTERN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\bFR\d+\b").unwrap());
static TEST_NAME_PATTERN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\bfn\s+(\w+)").unwrap());
static TAG_TOKEN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^fr\d+$").unwrap());

#[derive(Debug, Clone, Default)]
pub struct RequirementSources {
    pub requirements: String,
    pub documents: BTreeMap<String, String>,
    pub tests: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProblemKind {
    DuplicateRequirement,
    DanglingReference,
    OrphanTestTag,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub kind: ProblemKind,
    pub id: String,
    pub file: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Coverage {
    pub id: String,
    pub documents: Vec<String>,
    pub tests: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequirementsReport {
    pub problems: Vec<Problem>,
    pub coverage: Vec<Coverage>,
}

fn unique(values: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut seen = BTreeSet::new();
    values
        .into_iter()
        .filter(|value| seen.insert(value.clone()))
        .collect()
}

fn number_of(id: &str) -> u64 {
    id[2..].parse().unwrap_or(0)
}

fn numeric_order(ids: &mut [String]) {
    ids.sort_by_key(|id| number_of(id));
}

pub fn defined_ids(requirements: &str) -> Vec<String> {
    HEADING_PATTERN
        .captures_iter(requirements)
        .map(|captures| captures[1].to_string())
        .collect()
}

pub fn referenced_ids(text: &str) -> Vec<String> {
    let mut ids = unique(
        ID_PATTERN
            .find_iter(text)
            .map(|found| found.as_str().to_string()),
    );
    numeric_order(&mut ids);
    ids
}

pub fn test_name_ids(source: &str) -> Vec<String> {
    let mut ids = unique(
        TEST_NAME_PATTERN
            .captures_iter(source)
            .flat_map(|captures| {
                captures[1]
                    .split('_')
                    .filter(|token| TAG_TOKEN.is_match(token))
                    .map(|token| token.to_uppercase())
                    .collect::<Vec<_>>()
            }),
    );
    numeric_order(&mut ids);
    ids
}

fn duplicates(ids: &[String]) -> Vec<String> {
    unique(
        ids.iter()
            .enumerate()
            .filter(|(index, id)| ids.iter().position(|other| other == *id) != Some(*index))
            .map(|(_, id)| id.clone()),
    )
}

fn files_mentioning(ids_by_file: &BTreeMap<String, Vec<String>>, id: &str) -> Vec<String> {
    ids_by_file
        .iter()
        .filter(|(_, ids)| ids.iter().any(|candidate| candidate == id))
        .map(|(file, _)| file.clone())
        .collect()
}

fn ids_by_file(
    files: &BTreeMap<String, String>,
    read: fn(&str) -> Vec<String>,
) -> BTreeMap<String, Vec<String>> {
    files
        .iter()
        .map(|(file, text)| (file.clone(), read(text)))
        .collect()
}

fn unknown_ids(
    ids_by_file: &BTreeMap<String, Vec<String>>,
    known: &BTreeSet<String>,
    kind: ProblemKind,
) -> Vec<Problem> {
    ids_by_file
        .iter()
        .flat_map(|(file, ids)| {
            ids.iter()
                .filter(|id| !known.contains(*id))
                .map(|id| Problem {
                    kind,
                    id: id.clone(),
                    file: Some(file.clone()),
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

pub fn check_requirements(sources: &RequirementSources) -> RequirementsReport {
    let defined = defined_ids(&sources.requirements);
    let known: BTreeSet<String> = defined.iter().cloned().collect();
    let document_ids = ids_by_file(&sources.documents, referenced_ids);
    let test_ids = ids_by_file(&sources.tests, test_name_ids);

    let mut problems: Vec<Problem> = duplicates(&defined)
        .into_iter()
        .map(|id| Problem {
            kind: ProblemKind::DuplicateRequirement,
            id,
            file: None,
        })
        .collect();
    problems.extend(unknown_ids(
        &document_ids,
        &known,
        ProblemKind::DanglingReference,
    ));
    problems.extend(unknown_ids(&test_ids, &known, ProblemKind::OrphanTestTag));

    let mut ordered = unique(defined);
    numeric_order(&mut ordered);
    RequirementsReport {
        problems,
        coverage: ordered
            .into_iter()
            .map(|id| Coverage {
                documents: files_mentioning(&document_ids, &id),
                tests: files_mentioning(&test_ids, &id),
                id,
            })
            .collect(),
    }
}

pub fn untested(report: &RequirementsReport) -> Vec<String> {
    report
        .coverage
        .iter()
        .filter(|entry| entry.tests.is_empty())
        .map(|entry| entry.id.clone())
        .collect()
}

fn describe_problem(problem: &Problem) -> String {
    let location = problem
        .file
        .as_ref()
        .map(|file| format!(" in {file}"))
        .unwrap_or_default();
    let id = &problem.id;
    match problem.kind {
        ProblemKind::DuplicateRequirement => {
            format!("{id} is defined more than once in REQUIREMENTS.md")
        }
        ProblemKind::DanglingReference => {
            format!("{id} is referenced{location} but REQUIREMENTS.md does not define it")
        }
        ProblemKind::OrphanTestTag => {
            format!(
                "{id} is tagged in a test name{location} but REQUIREMENTS.md does not define it"
            )
        }
    }
}

pub fn report_lines(report: &RequirementsReport) -> Vec<String> {
    let missing = untested(report);
    let mut lines: Vec<String> = report
        .problems
        .iter()
        .map(|problem| format!("error: {}", describe_problem(problem)))
        .collect();
    if !missing.is_empty() {
        lines.push(format!("untested: {}", missing.join(", ")));
    }
    lines.push(format!(
        "{} requirements, {} with a tagged test",
        report.coverage.len(),
        report.coverage.len() - missing.len()
    ));
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    const REQUIREMENTS: &str = "### FR1 — record\n\n### FR2 — select\n\n### FR10 — dry run";
    const FEATURES: &str = "docs/developer/references/features.md";

    fn test_fn(name: &str) -> String {
        format!("fn {name}() {{}}")
    }

    fn test_file(names: &[&str]) -> BTreeMap<String, String> {
        BTreeMap::from([(
            "tests/a.rs".to_string(),
            names
                .iter()
                .map(|name| test_fn(name))
                .collect::<Vec<_>>()
                .join("\n"),
        )])
    }

    fn documents(text: &str) -> BTreeMap<String, String> {
        BTreeMap::from([(FEATURES.to_string(), text.to_string())])
    }

    fn sources(
        requirements: &str,
        documents: BTreeMap<String, String>,
        tests: BTreeMap<String, String>,
    ) -> RequirementSources {
        RequirementSources {
            requirements: requirements.to_string(),
            documents,
            tests,
        }
    }

    fn ids(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn reads_the_requirement_headings_and_nothing_else() {
        let text = "# Title\n### FR1 — a\nSee FR7 for more.\n#### FR3 — nested\n### FR12";
        assert_eq!(defined_ids(text), ids(&["FR1", "FR12"]));
    }

    #[test]
    fn lists_each_referenced_id_once_in_numeric_order() {
        assert_eq!(
            referenced_ids("FR10, FR2 and FR10 again, but not FR, FRx or XFR3"),
            ids(&["FR2", "FR10"])
        );
    }

    #[test]
    fn reads_ids_from_test_function_names() {
        let source = [
            test_fn("fr1_records"),
            test_fn("fr2_selects"),
            test_fn("fr10_dry_run"),
            test_fn("fr3_fr4_share_a_test"),
        ]
        .join("\n");
        assert_eq!(
            test_name_ids(&source),
            ids(&["FR1", "FR2", "FR3", "FR4", "FR10"])
        );
    }

    #[test]
    fn reads_an_id_that_follows_other_words_in_the_name() {
        assert_eq!(test_name_ids(&test_fn("selects_fr5_only")), ids(&["FR5"]));
    }

    #[test]
    fn ignores_ids_outside_function_names() {
        let source = format!(
            "let id = \"FR1\";\n{}\nassert_eq!(id, \"FR2\");",
            test_fn("works")
        );
        assert_eq!(test_name_ids(&source), Vec::<String>::new());
    }

    #[test]
    fn ignores_words_that_only_look_like_ids() {
        assert_eq!(
            test_name_ids(&test_fn("fr_value_and_fr1x_and_afr2")),
            Vec::<String>::new()
        );
    }

    #[test]
    fn passes_when_every_reference_and_tag_points_at_a_defined_requirement() {
        let report = check_requirements(&sources(
            REQUIREMENTS,
            documents("FR1 and FR2"),
            test_file(&["fr1_works"]),
        ));
        assert_eq!(report.problems, vec![]);
    }

    #[test]
    fn flags_a_document_reference_to_a_requirement_that_does_not_exist() {
        let report = check_requirements(&sources(
            REQUIREMENTS,
            documents("Planned (FR99)"),
            BTreeMap::new(),
        ));
        assert_eq!(
            report.problems,
            vec![Problem {
                kind: ProblemKind::DanglingReference,
                id: "FR99".to_string(),
                file: Some(FEATURES.to_string()),
            }]
        );
    }

    #[test]
    fn flags_a_test_tag_for_a_requirement_that_does_not_exist() {
        let report = check_requirements(&sources(
            REQUIREMENTS,
            BTreeMap::new(),
            test_file(&["fr42_works"]),
        ));
        assert_eq!(
            report.problems,
            vec![Problem {
                kind: ProblemKind::OrphanTestTag,
                id: "FR42".to_string(),
                file: Some("tests/a.rs".to_string()),
            }]
        );
    }

    #[test]
    fn flags_a_requirement_defined_twice() {
        let report = check_requirements(&sources(
            "### FR1 — a\n### FR1 — again",
            BTreeMap::new(),
            BTreeMap::new(),
        ));
        assert_eq!(
            report.problems,
            vec![Problem {
                kind: ProblemKind::DuplicateRequirement,
                id: "FR1".to_string(),
                file: None,
            }]
        );
    }

    #[test]
    fn keeps_a_requirement_with_no_document_and_no_test_in_the_matrix() {
        let report = check_requirements(&sources(
            REQUIREMENTS,
            documents("FR1"),
            test_file(&["fr1_works"]),
        ));
        assert_eq!(
            report.coverage,
            vec![
                Coverage {
                    id: "FR1".to_string(),
                    documents: vec![FEATURES.to_string()],
                    tests: vec!["tests/a.rs".to_string()],
                },
                Coverage {
                    id: "FR2".to_string(),
                    documents: vec![],
                    tests: vec![],
                },
                Coverage {
                    id: "FR10".to_string(),
                    documents: vec![],
                    tests: vec![],
                },
            ]
        );
    }

    #[test]
    fn lists_the_untested_requirements() {
        let report = check_requirements(&sources(
            REQUIREMENTS,
            documents("FR1"),
            test_file(&["fr1_works"]),
        ));
        assert_eq!(untested(&report), ids(&["FR2", "FR10"]));
    }

    #[test]
    fn orders_the_matrix_numerically_and_not_alphabetically() {
        let report = check_requirements(&sources(REQUIREMENTS, BTreeMap::new(), BTreeMap::new()));
        let order: Vec<&str> = report
            .coverage
            .iter()
            .map(|entry| entry.id.as_str())
            .collect();
        assert_eq!(order, vec!["FR1", "FR2", "FR10"]);
    }

    #[test]
    fn prints_each_problem_the_untested_ids_and_a_summary() {
        let report = check_requirements(&sources(
            REQUIREMENTS,
            documents("FR99"),
            test_file(&["fr1_works"]),
        ));
        assert_eq!(
            report_lines(&report),
            ids(&[
                "error: FR99 is referenced in docs/developer/references/features.md but REQUIREMENTS.md does not define it",
                "untested: FR2, FR10",
                "3 requirements, 1 with a tagged test",
            ])
        );
    }

    #[test]
    fn prints_only_the_summary_when_everything_is_tested() {
        let report = check_requirements(&sources(
            "### FR1 — a",
            BTreeMap::new(),
            test_file(&["fr1_works"]),
        ));
        assert_eq!(
            report_lines(&report),
            ids(&["1 requirements, 1 with a tagged test"])
        );
    }
}
