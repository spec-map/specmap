use regex::Regex;
use std::sync::LazyLock;

pub struct Mutation {
    pub name: &'static str,
    pub apply: fn(&str) -> String,
}

fn pattern(source: &str) -> Regex {
    Regex::new(source).unwrap()
}

static DSL: LazyLock<Regex> = LazyLock::new(|| {
    pattern(
        r"^\s*(validates?|validate|validates_\w+|belongs_to|has_many|has_one|has_and_belongs_to_many|enum|scope|before_\w+|after_\w+|around_\w+|rescue_from|delegate|attribute|include|extend|prepend|default_scope|encrypts|alias_method|class_attribute|primary_abstract_class|default|layout|define_\w+)\b",
    )
});
static ENDLESS_METHOD: LazyLock<Regex> = LazyLock::new(|| pattern(r"^(\s*def\s+[^=\n]+?)\s=\s.+$"));
static METHOD_START: LazyLock<Regex> = LazyLock::new(|| pattern(r"^\s*def\s"));
static ENDS_WITH_END: LazyLock<Regex> = LazyLock::new(|| pattern(r"\bend\s*$"));
static CONTINUES: LazyLock<Regex> = LazyLock::new(|| pattern(r"[,({\[]\s*$|\\\s*$"));
static CONSTANT: LazyLock<Regex> = LazyLock::new(|| pattern(r"^(\s*[A-Z][A-Z0-9_]*\s*=\s*)(.+)$"));
static WHOLE_NUMBER: LazyLock<Regex> = LazyLock::new(|| pattern(r"^\d+$"));
static FRACTION: LazyLock<Regex> = LazyLock::new(|| pattern(r"^\d*\.\d+$"));
static DOUBLE_QUOTED: LazyLock<Regex> = LazyLock::new(|| pattern(r#"^"[^"]*"$"#));
static YAML_COMMENT: LazyLock<Regex> = LazyLock::new(|| pattern(r"^\s*#"));
static YAML_ITEM: LazyLock<Regex> = LazyLock::new(|| pattern(r"^\s*-\s+\S"));
static YAML_NUMBER: LazyLock<Regex> =
    LazyLock::new(|| pattern(r"^(\s*[\w.-]+:\s+)(\d+(?:\.\d+)?)\s*$"));
static YAML_WORD: LazyLock<Regex> =
    LazyLock::new(|| pattern(r"^(\s*[\w.-]+:\s+)([A-Za-z][\w .'-]*)\s*$"));
static ROUTE: LazyLock<Regex> = LazyLock::new(|| {
    pattern(r"^\s*(get|post|patch|put|delete|match|resources?|root|direct|mount|draw)\b")
});
static OPENS_BLOCK: LazyLock<Regex> = LazyLock::new(|| pattern(r"\bdo(\s*\|[^|]*\|)?\s*$"));
static FACTORY: LazyLock<Regex> = LazyLock::new(|| pattern(r"^(\s*)factory\s+:\w+.*\bdo\s*$"));
static ROUTES_FILE: LazyLock<Regex> = LazyLock::new(|| pattern(r"^config/routes(\.rb|/)"));

fn per_line(source: &str, change: impl Fn(&str) -> String) -> String {
    source
        .split('\n')
        .map(change)
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn break_methods(source: &str) -> String {
    per_line(source, |line| {
        if let Some(endless) = ENDLESS_METHOD.captures(line) {
            return format!("{} = raise(\"mutation\")", &endless[1]);
        }
        if METHOD_START.is_match(line) && !ENDS_WITH_END.is_match(line) {
            return format!("{line}\n    raise \"mutation\"");
        }
        line.to_string()
    })
}

pub fn remove_declarations(source: &str) -> String {
    let lines: Vec<&str> = source.split('\n').collect();
    let mut out: Vec<String> = Vec::new();
    let mut index = 0;
    while index < lines.len() {
        if !DSL.is_match(lines[index]) {
            out.push(lines[index].to_string());
            index += 1;
            continue;
        }
        let mut last = index;
        while last + 1 < lines.len() && CONTINUES.is_match(lines[last]) {
            last += 1;
        }
        for line in &lines[index..=last] {
            out.push(format!("# removed: {}", line.trim()));
        }
        index = last + 1;
    }
    out.join("\n")
}

fn shifted(number: &str) -> String {
    let value: f64 = number.parse().unwrap();
    format!("{}", value + 1000.0)
}

pub fn tweak_constants(source: &str) -> String {
    per_line(source, |line| {
        let Some(found) = CONSTANT.captures(line) else {
            return line.to_string();
        };
        let value = &found[2];
        if WHOLE_NUMBER.is_match(value) || FRACTION.is_match(value) {
            return format!("{}{}", &found[1], shifted(value));
        }
        if DOUBLE_QUOTED.is_match(value) {
            return format!("{}\"mutated\"", &found[1]);
        }
        line.to_string()
    })
}

pub fn tweak_yaml(source: &str) -> String {
    per_line(source, |line| {
        if YAML_COMMENT.is_match(line) {
            return line.to_string();
        }
        if YAML_ITEM.is_match(line) {
            return format!("# removed: {}", line.trim());
        }
        if let Some(number) = YAML_NUMBER.captures(line) {
            return format!("{}{}", &number[1], shifted(&number[2]));
        }
        if let Some(word) = YAML_WORD.captures(line) {
            return format!("{}\"mutated\"", &word[1]);
        }
        line.to_string()
    })
}

pub fn remove_routes(source: &str) -> String {
    per_line(source, |line| {
        if ROUTE.is_match(line) && !OPENS_BLOCK.is_match(line) {
            format!("# removed: {}", line.trim())
        } else {
            line.to_string()
        }
    })
}

pub fn break_factories(source: &str) -> String {
    per_line(source, |line| match FACTORY.captures(line) {
        Some(opened) => format!(
            "{line}\n{}  initialize_with {{ raise \"mutation\" }}",
            &opened[1]
        ),
        None => line.to_string(),
    })
}

fn raise_in_template(source: &str) -> String {
    format!("<% raise \"mutation\" %>\n{source}")
}

fn broken_yaml(source: &str) -> String {
    format!("{source}\n: [broken")
}

pub fn mutations_for(file: &str) -> Vec<Mutation> {
    if ROUTES_FILE.is_match(file) {
        return vec![Mutation {
            name: "remove-routes",
            apply: remove_routes,
        }];
    }
    if file.starts_with("spec/factories/") {
        return vec![Mutation {
            name: "break-factories",
            apply: break_factories,
        }];
    }
    if file.ends_with(".rb") {
        return vec![
            Mutation {
                name: "break-methods",
                apply: break_methods,
            },
            Mutation {
                name: "remove-declarations",
                apply: remove_declarations,
            },
            Mutation {
                name: "tweak-constants",
                apply: tweak_constants,
            },
        ];
    }
    if file.ends_with(".erb") {
        return vec![Mutation {
            name: "raise-in-template",
            apply: raise_in_template,
        }];
    }
    if file.ends_with(".yml") {
        return vec![
            Mutation {
                name: "tweak-values",
                apply: tweak_yaml,
            },
            Mutation {
                name: "broken-yaml",
                apply: broken_yaml,
            },
        ];
    }
    vec![]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_single_line_routes_and_keeps_blocks_intact() {
        let out = remove_routes(
            "namespace :api do\n  resources :shelves do\n    resources :rows, only: %i[create]\n    get :export, on: :member\n  end\nend\ndraw(:admin)",
        );
        assert_eq!(
            out,
            "namespace :api do\n  resources :shelves do\n# removed: resources :rows, only: %i[create]\n# removed: get :export, on: :member\n  end\nend\n# removed: draw(:admin)"
        );
    }

    #[test]
    fn makes_every_factory_with_a_block_raise_when_built() {
        let out = break_factories(
            "FactoryBot.define do\n  factory :shelf do\n    workspace\n  end\n  factory :archived_shelf, parent: :shelf\nend",
        );
        assert_eq!(
            out,
            "FactoryBot.define do\n  factory :shelf do\n    initialize_with { raise \"mutation\" }\n    workspace\n  end\n  factory :archived_shelf, parent: :shelf\nend"
        );
    }

    #[test]
    fn breaks_block_methods() {
        let out = break_methods("def a\n  1\nend\ndef b = 2\n");
        assert!(out.contains("def a\n    raise \"mutation\""));
    }

    #[test]
    fn breaks_endless_methods() {
        let out = break_methods("def a\n  1\nend\ndef b = 2\n");
        assert!(out.contains("def b = raise(\"mutation\")"));
    }

    #[test]
    fn removes_a_multi_line_declaration() {
        let out = remove_declarations(
            "class A\n  validates :x,\n    presence: true\n  belongs_to :user\n  def y; end\nend",
        );
        assert!(out.contains("# removed: validates :x,"));
        assert!(out.contains("# removed: presence: true"));
    }

    #[test]
    fn removes_a_single_line_declaration_and_keeps_methods() {
        let out = remove_declarations(
            "class A\n  validates :x,\n    presence: true\n  belongs_to :user\n  def y; end\nend",
        );
        assert!(out.contains("# removed: belongs_to :user"));
        assert!(out.contains("def y; end"));
    }

    #[test]
    fn removes_mailer_and_record_declarations() {
        let out = remove_declarations(
            "  default from: \"a\"\n  layout \"mailer\"\n  primary_abstract_class",
        );
        assert!(
            !Regex::new(r"(?m)^\s*(default|layout|primary)")
                .unwrap()
                .is_match(&out)
        );
    }

    #[test]
    fn tweaks_constants() {
        assert_eq!(
            tweak_constants("  MAX = 5\n  NAME = \"a\"\n  LIST = %w[a]"),
            "  MAX = 1005\n  NAME = \"mutated\"\n  LIST = %w[a]"
        );
    }

    #[test]
    fn tweaks_yaml_values_and_list_items() {
        assert_eq!(
            tweak_yaml("seats: 2\nplan: free\nactions:\n  - view\n# c"),
            "seats: 1002\nplan: \"mutated\"\nactions:\n# removed: - view\n# c"
        );
    }
}
