use anyhow::{Context, Result, bail};
use serde_yaml_ng::{Mapping, Value};
use std::collections::BTreeMap;
use std::path::Path;

pub const STATE_DIR: &str = ".specmap";
pub const CONFIG_FILE: &str = ".specmap/specmap.yml";
pub const STATE_GITIGNORE: &str = ".specmap/.gitignore";
pub const STATE_GITIGNORE_CONTENT: &str = "*\n!.gitignore\n!specmap.yml\n";
pub const CONFIG_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub test_runner: String,
    pub test_globs: Vec<String>,
    pub test_command: Vec<String>,
    pub mandatory_test_globs: Vec<String>,
    pub full_run_globs: Vec<String>,
    pub ignore_globs: Vec<String>,
    pub env: BTreeMap<String, String>,
    pub constant_registries: Vec<String>,
    pub route_files: Vec<String>,
    pub dependents_only_globs: Vec<String>,
    pub max_map_age_hours: Option<u64>,
}

fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| value.to_string()).collect()
}

impl Default for Config {
    fn default() -> Self {
        Self {
            test_runner: "rspec".to_string(),
            test_globs: strings(&["spec/**/*_spec.rb"]),
            test_command: strings(&["bundle", "exec", "rspec"]),
            mandatory_test_globs: vec![],
            full_run_globs: strings(&[
                "Gemfile",
                "Gemfile.lock",
                ".ruby-version",
                ".rspec",
                "db/schema.rb",
                "db/structure.sql",
            ]),
            ignore_globs: strings(&[
                "**/*.md",
                "docs/**",
                "log/**",
                "tmp/**",
                "coverage/**",
                "node_modules/**",
                "vendor/**",
            ]),
            env: BTreeMap::new(),
            constant_registries: vec![],
            route_files: vec![],
            dependents_only_globs: vec![],
            max_map_age_hours: None,
        }
    }
}

const FORMAT_CHANGES: [(u32, &[&str]); 1] = [(
    1,
    &[
        "\"global_globs\" became \"full_run_globs\"",
        "\"inventory_excludes\" became part of \"ignore_globs\", which now also keeps files out of the fingerprints and out of spec discovery",
        "\"state_dir\" was removed",
    ],
)];

const KNOWN_KEYS: [&str; 12] = [
    "version",
    "test_runner",
    "test_globs",
    "test_command",
    "mandatory_test_globs",
    "full_run_globs",
    "ignore_globs",
    "env",
    "constant_registries",
    "route_files",
    "dependents_only_globs",
    "max_map_age_hours",
];

fn changes_since(version: u32) -> String {
    FORMAT_CHANGES
        .iter()
        .filter(|(introduced, _)| *introduced > version)
        .flat_map(|(_, changes)| changes.iter().copied())
        .collect::<Vec<_>>()
        .join("; ")
}

fn check_version(version: Option<&Value>) -> Result<()> {
    let update = format!("Update the file, then set \"version: {CONFIG_VERSION}\"");
    let value = match version {
        None | Some(Value::Null) => bail!(
            "no \"version\" key, so this file is older than config version 1. Since then: {}. {update}",
            changes_since(0)
        ),
        Some(value) => value,
    };
    let number = match value.as_u64() {
        Some(number) if number >= 1 => number,
        _ => bail!("\"version\" must be a whole number, and this specmap reads {CONFIG_VERSION}"),
    };
    let version = u32::try_from(number).unwrap_or(u32::MAX);
    if version > CONFIG_VERSION {
        bail!(
            "config version {version} is newer than this specmap reads ({CONFIG_VERSION}): upgrade specmap"
        );
    }
    if version < CONFIG_VERSION {
        bail!(
            "config version {version} is older than this specmap reads ({CONFIG_VERSION}). Since then: {}. {update}",
            changes_since(version)
        );
    }
    Ok(())
}

fn string_list(raw: &Mapping, key: &str, fallback: &[String]) -> Result<Vec<String>> {
    match raw.get(key) {
        None | Some(Value::Null) => Ok(fallback.to_vec()),
        Some(Value::Sequence(items)) => items
            .iter()
            .map(|item| item.as_str().map(str::to_string))
            .collect::<Option<Vec<_>>>()
            .with_context(|| format!("\"{key}\" must be a list of strings")),
        Some(_) => bail!("\"{key}\" must be a list of strings"),
    }
}

fn positive_whole_number(raw: &Mapping, key: &str) -> Result<Option<u64>> {
    match raw.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Number(number)) => number
            .as_u64()
            .filter(|value| *value > 0)
            .map(Some)
            .with_context(|| format!("\"{key}\" must be a whole number above 0")),
        Some(_) => bail!("\"{key}\" must be a whole number above 0"),
    }
}

fn command(raw: &Mapping, fallback: &[String]) -> Result<Vec<String>> {
    let value = string_list(raw, "test_command", fallback)?;
    if value
        .first()
        .map(|program| program.trim())
        .unwrap_or("")
        .is_empty()
    {
        bail!("\"test_command\" must name a program to run");
    }
    Ok(value)
}

fn environment(value: Option<&Value>) -> Result<BTreeMap<String, String>> {
    let mapping = match value {
        None | Some(Value::Null) => return Ok(BTreeMap::new()),
        Some(Value::Mapping(mapping)) => mapping,
        Some(_) => bail!("\"env\" must be a mapping of names to values"),
    };
    mapping
        .iter()
        .map(|(name, value)| {
            let name = key_name(name);
            let text = match value {
                Value::String(text) => text.clone(),
                Value::Number(number) => number.to_string(),
                Value::Bool(flag) => flag.to_string(),
                _ => bail!("\"env.{name}\" must be a string, number or boolean"),
            };
            Ok((name, text))
        })
        .collect()
}

fn key_name(key: &Value) -> String {
    match key {
        Value::String(text) => text.clone(),
        other => serde_yaml_ng::to_string(other)
            .unwrap_or_default()
            .trim()
            .to_string(),
    }
}

pub fn parse_config(source: &str) -> Result<Config> {
    let parsed: Value =
        serde_yaml_ng::from_str(source).map_err(|error| anyhow::anyhow!("{error}"))?;
    let raw = match parsed {
        Value::Null => Mapping::new(),
        Value::Mapping(mapping) => mapping,
        _ => bail!("the config must be a mapping of keys to values"),
    };
    check_version(raw.get("version"))?;
    if raw.contains_key("state_dir") {
        bail!(
            "\"state_dir\" is no longer a setting: the map, the traces and the logs are always in {STATE_DIR}/. Remove the key, and move the old folder's map/ there or run specmap map"
        );
    }
    if raw.contains_key("inventory_excludes") {
        bail!("\"inventory_excludes\" is now part of \"ignore_globs\": move its globs there");
    }
    if raw.contains_key("global_globs") {
        bail!("\"global_globs\" is now \"full_run_globs\": rename the key");
    }
    let unknown: Vec<String> = raw
        .keys()
        .map(key_name)
        .filter(|key| !KNOWN_KEYS.contains(&key.as_str()))
        .collect();
    if !unknown.is_empty() {
        let plural = if unknown.len() > 1 { "s" } else { "" };
        bail!("unknown key{plural}: {}", unknown.join(", "));
    }
    let defaults = Config::default();
    match raw.get("test_runner") {
        None | Some(Value::Null) => {}
        Some(Value::String(runner)) if runner == "rspec" => {}
        Some(other) => {
            let shown = match other {
                Value::String(text) => text.clone(),
                other => key_name(other),
            };
            bail!("unsupported test_runner \"{shown}\" (only \"rspec\")");
        }
    }
    Ok(Config {
        test_runner: defaults.test_runner.clone(),
        test_globs: string_list(&raw, "test_globs", &defaults.test_globs)?,
        test_command: command(&raw, &defaults.test_command)?,
        mandatory_test_globs: string_list(
            &raw,
            "mandatory_test_globs",
            &defaults.mandatory_test_globs,
        )?,
        full_run_globs: string_list(&raw, "full_run_globs", &defaults.full_run_globs)?,
        ignore_globs: string_list(&raw, "ignore_globs", &defaults.ignore_globs)?,
        env: environment(raw.get("env"))?,
        constant_registries: string_list(
            &raw,
            "constant_registries",
            &defaults.constant_registries,
        )?,
        route_files: string_list(&raw, "route_files", &defaults.route_files)?,
        dependents_only_globs: string_list(
            &raw,
            "dependents_only_globs",
            &defaults.dependents_only_globs,
        )?,
        max_map_age_hours: positive_whole_number(&raw, "max_map_age_hours")?,
    })
}

pub fn load_config(root: &Path) -> Result<Config> {
    let path = root.join(CONFIG_FILE);
    if !path.exists() {
        return Ok(Config::default());
    }
    let source = std::fs::read_to_string(&path)
        .map_err(|error| anyhow::anyhow!("{CONFIG_FILE}: {error}"))?;
    parse_config(&source).map_err(|error| anyhow::anyhow!("{CONFIG_FILE}: {error}"))
}

pub fn config_text_without_env(root: &Path) -> Result<Option<String>> {
    let path = root.join(CONFIG_FILE);
    if !path.exists() {
        return Ok(None);
    }
    let source = std::fs::read_to_string(&path)
        .map_err(|error| anyhow::anyhow!("{CONFIG_FILE}: {error}"))?;
    Ok(Some(without_env(&source)?))
}

fn without_env(source: &str) -> Result<String> {
    let mut document: Value =
        serde_yaml_ng::from_str(source).map_err(|error| anyhow::anyhow!("{error}"))?;
    if let Value::Mapping(mapping) = &mut document {
        mapping.remove("env");
    }
    serde_yaml_ng::to_string(&document).map_err(|error| anyhow::anyhow!("{error}"))
}

pub const DEFAULT_CONFIG_YAML: &str = "# specmap configuration

# The format of this file, not the version of specmap.
version: 1

test_runner: rspec
test_globs: [\"spec/**/*_spec.rb\"]
test_command: [\"bundle\", \"exec\", \"rspec\"]

# Specs that always run: glob-based discovery, external services, ...
mandatory_test_globs: []

# A change to any of these selects every spec.
full_run_globs: [\"Gemfile\", \"Gemfile.lock\", \".ruby-version\", \".rspec\", \"db/schema.rb\", \"db/structure.sql\"]

# Files specmap never looks at: they are not fingerprinted, a change to one
# selects nothing, and a spec file among them is never run.
ignore_globs: [\"**/*.md\", \"docs/**\", \"log/**\", \"tmp/**\", \"coverage/**\", \"node_modules/**\", \"vendor/**\"]

env:
  RAILS_ENV: test
";

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    fn error_of(source: &str) -> String {
        parse_config(source).unwrap_err().to_string()
    }

    const NO_VERSION: &str = "no \"version\" key, so this file is older than config version 1. Since then: \"global_globs\" became \"full_run_globs\"; \"inventory_excludes\" became part of \"ignore_globs\", which now also keeps files out of the fingerprints and out of spec discovery; \"state_dir\" was removed. Update the file, then set \"version: 1\"";

    #[test]
    fn uses_the_defaults_for_a_document_with_only_its_version() {
        assert_eq!(parse_config("version: 1\n").unwrap(), Config::default());
    }

    #[test]
    fn refuses_an_empty_file_which_has_no_version() {
        assert_eq!(error_of(""), NO_VERSION);
    }

    #[test]
    fn refuses_a_file_without_a_version_key() {
        assert_eq!(error_of("test_runner: rspec\n"), NO_VERSION);
    }

    #[test]
    fn refuses_a_null_version() {
        assert_eq!(error_of("version:\n"), NO_VERSION);
    }

    #[test]
    fn refuses_a_file_with_no_version_before_it_looks_at_any_key() {
        assert!(
            error_of("ignore_globs: [\"**/*.md\"]\nbogus: 1\n").starts_with("no \"version\" key")
        );
    }

    #[test]
    fn refuses_a_quoted_version() {
        assert_eq!(
            error_of("version: \"1\"\n"),
            "\"version\" must be a whole number, and this specmap reads 1"
        );
    }

    #[test]
    fn refuses_a_fractional_version() {
        assert_eq!(
            error_of("version: 1.5\n"),
            "\"version\" must be a whole number, and this specmap reads 1"
        );
    }

    #[test]
    fn refuses_a_zero_version() {
        assert_eq!(
            error_of("version: 0\n"),
            "\"version\" must be a whole number, and this specmap reads 1"
        );
    }

    #[test]
    fn refuses_a_negative_version() {
        assert_eq!(
            error_of("version: -1\n"),
            "\"version\" must be a whole number, and this specmap reads 1"
        );
    }

    #[test]
    fn refuses_a_boolean_version() {
        assert_eq!(
            error_of("version: true\n"),
            "\"version\" must be a whole number, and this specmap reads 1"
        );
    }

    #[test]
    fn refuses_a_list_version() {
        assert_eq!(
            error_of("version: [1]\n"),
            "\"version\" must be a whole number, and this specmap reads 1"
        );
    }

    #[test]
    fn refuses_a_version_newer_than_it_reads_instead_of_guessing() {
        assert_eq!(
            error_of("version: 2\n"),
            "config version 2 is newer than this specmap reads (1): upgrade specmap"
        );
    }

    #[test]
    fn reads_every_key() {
        let config = parse_config(indoc! {r#"
            version: 1
            test_runner: rspec
            test_globs: ["spec/**/*_spec.rb"]
            test_command: ["bundle", "exec", "parallel_rspec", "-n", "4"]
            mandatory_test_globs:
              - spec/a_spec.rb
            full_run_globs: [Gemfile]
            ignore_globs: ["**/*.md"]
            env:
              RAILS_ENV: test
            constant_registries: [lib/feature_flags/registry.rb]
            route_files: [config/routes.rb, "config/routes/**/*.rb"]
            dependents_only_globs: ["spec/factories/**"]
        "#})
        .unwrap();
        let expected = Config {
            test_runner: "rspec".to_string(),
            test_globs: vec!["spec/**/*_spec.rb".to_string()],
            test_command: ["bundle", "exec", "parallel_rspec", "-n", "4"]
                .map(String::from)
                .to_vec(),
            mandatory_test_globs: vec!["spec/a_spec.rb".to_string()],
            full_run_globs: vec!["Gemfile".to_string()],
            ignore_globs: vec!["**/*.md".to_string()],
            env: BTreeMap::from([("RAILS_ENV".to_string(), "test".to_string())]),
            constant_registries: vec!["lib/feature_flags/registry.rb".to_string()],
            route_files: ["config/routes.rb", "config/routes/**/*.rb"]
                .map(String::from)
                .to_vec(),
            dependents_only_globs: vec!["spec/factories/**".to_string()],
            max_map_age_hours: None,
        };
        assert_eq!(config, expected);
    }

    #[test]
    fn falls_back_to_the_default_for_an_empty_list() {
        let config = parse_config("version: 1\nmandatory_test_globs:\nenv:\n").unwrap();
        assert_eq!(
            config.mandatory_test_globs,
            Config::default().mandatory_test_globs
        );
    }

    #[test]
    fn falls_back_to_no_env_for_an_empty_env() {
        let config = parse_config("version: 1\nmandatory_test_globs:\nenv:\n").unwrap();
        assert!(config.env.is_empty());
    }

    #[test]
    fn passes_numbers_and_booleans_in_env_as_strings() {
        let config = parse_config("version: 1\nenv:\n  PORT: 5432\n  VERBOSE: true\n").unwrap();
        assert_eq!(
            config.env,
            BTreeMap::from([
                ("PORT".to_string(), "5432".to_string()),
                ("VERBOSE".to_string(), "true".to_string()),
            ])
        );
    }

    #[test]
    fn keeps_globs_that_start_with_a_wildcard_when_quoted() {
        let config = parse_config("version: 1\nignore_globs: [\"**/*.md\"]").unwrap();
        assert_eq!(config.ignore_globs, vec!["**/*.md".to_string()]);
    }

    #[test]
    fn rejects_an_unknown_key_instead_of_silently_ignoring_it() {
        assert!(
            error_of("version: 1\nmandatory_test_glob: [a]")
                .contains("unknown key: mandatory_test_glob")
        );
    }

    #[test]
    fn rejects_a_scalar_where_a_list_is_expected() {
        assert!(
            error_of("version: 1\nfull_run_globs: Gemfile")
                .contains("\"full_run_globs\" must be a list")
        );
    }

    #[test]
    fn rejects_a_list_with_a_number_in_it() {
        assert!(
            error_of("version: 1\nmandatory_test_globs: [1]").contains("\"mandatory_test_globs\"")
        );
    }

    #[test]
    fn rejects_an_env_that_is_not_a_mapping() {
        assert!(error_of("version: 1\nenv: [a]").contains("\"env\" must be a mapping"));
    }

    #[test]
    fn rejects_an_env_value_that_is_a_list() {
        assert!(error_of("version: 1\nenv:\n  A: [x]").contains("\"env.A\""));
    }

    #[test]
    fn rejects_an_empty_test_command() {
        assert_eq!(
            error_of("version: 1\ntest_command: []"),
            "\"test_command\" must name a program to run"
        );
    }

    #[test]
    fn rejects_a_blank_test_command_program() {
        assert_eq!(
            error_of("version: 1\ntest_command: [\"\"]"),
            "\"test_command\" must name a program to run"
        );
    }

    #[test]
    fn rejects_a_test_command_whose_program_is_whitespace() {
        assert_eq!(
            error_of("version: 1\ntest_command: [\"  \", \"rspec\"]"),
            "\"test_command\" must name a program to run"
        );
    }

    #[test]
    fn rejects_a_document_that_is_not_a_mapping() {
        assert!(error_of("- a\n- b\n").contains("mapping"));
    }

    #[test]
    fn rejects_an_unsupported_runner() {
        assert!(error_of("version: 1\ntest_runner: minitest").contains("unsupported test_runner"));
    }

    #[test]
    fn rejects_duplicate_keys() {
        assert!(parse_config("version: 1\nfull_run_globs: [a]\nfull_run_globs: [b]\n").is_err());
    }

    #[test]
    fn says_the_folder_is_fixed_when_a_config_still_has_state_dir() {
        assert!(error_of("version: 1\nstate_dir: .custom\n").starts_with(
            "\"state_dir\" is no longer a setting: the map, the traces and the logs are always in .specmap/."
        ));
    }

    #[test]
    fn says_where_the_globs_go_when_a_config_still_has_inventory_excludes() {
        assert_eq!(
            error_of("version: 1\ninventory_excludes: [\"tmp/**\"]\n"),
            "\"inventory_excludes\" is now part of \"ignore_globs\": move its globs there"
        );
    }

    #[test]
    fn names_the_new_key_when_a_config_still_says_global_globs() {
        assert_eq!(
            error_of("version: 1\nglobal_globs: [Gemfile]\n"),
            "\"global_globs\" is now \"full_run_globs\": rename the key"
        );
    }

    #[test]
    fn parses_the_template_written_by_init_into_the_defaults() {
        let expected = Config {
            env: BTreeMap::from([("RAILS_ENV".to_string(), "test".to_string())]),
            ..Config::default()
        };
        assert_eq!(parse_config(DEFAULT_CONFIG_YAML).unwrap(), expected);
    }

    fn root_with_config(source: Option<&str>) -> tempfile::TempDir {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir(root.path().join(".specmap")).unwrap();
        if let Some(source) = source {
            std::fs::write(root.path().join(CONFIG_FILE), source).unwrap();
        }
        root
    }

    #[test]
    fn load_uses_the_defaults_when_there_is_no_config_file() {
        let root = root_with_config(None);
        assert_eq!(load_config(root.path()).unwrap(), Config::default());
    }

    #[test]
    fn load_reads_specmap_yml() {
        let root = root_with_config(Some("version: 1\nroute_files: [\"config/routes.rb\"]\n"));
        assert_eq!(
            load_config(root.path()).unwrap().route_files,
            vec!["config/routes.rb".to_string()]
        );
    }

    #[test]
    fn load_names_the_file_when_it_is_invalid() {
        let root = root_with_config(Some("version: 1\nbogus: 1\n"));
        assert!(
            load_config(root.path())
                .unwrap_err()
                .to_string()
                .starts_with(".specmap/specmap.yml: unknown key: bogus")
        );
    }

    #[test]
    fn leaves_the_map_age_limit_off_by_default() {
        assert_eq!(
            parse_config("version: 1\n").unwrap().max_map_age_hours,
            None
        );
    }

    #[test]
    fn reads_the_map_age_limit() {
        assert_eq!(
            parse_config("version: 1\nmax_map_age_hours: 25\n")
                .unwrap()
                .max_map_age_hours,
            Some(25)
        );
    }

    #[test]
    fn refuses_a_zero_map_age_limit() {
        assert_eq!(
            error_of("version: 1\nmax_map_age_hours: 0\n"),
            "\"max_map_age_hours\" must be a whole number above 0"
        );
    }

    #[test]
    fn refuses_a_text_map_age_limit() {
        assert_eq!(
            error_of("version: 1\nmax_map_age_hours: daily\n"),
            "\"max_map_age_hours\" must be a whole number above 0"
        );
    }
    #[test]
    fn the_config_text_for_a_server_drops_the_env_section() {
        let text = without_env(indoc! {"
            version: 1
            test_command: [\"bundle\", \"exec\", \"rspec\"]
            env:
              SECRET: hunter2
        "})
        .unwrap();
        assert_eq!(
            text,
            "version: 1\ntest_command:\n- bundle\n- exec\n- rspec\n"
        );
    }

    #[test]
    fn a_config_without_env_keeps_every_other_key() {
        let text = without_env("version: 1\nignore_globs: [a]\n").unwrap();
        assert_eq!(text, "version: 1\nignore_globs:\n- a\n");
    }

    #[test]
    fn a_project_without_a_config_file_sends_no_config_text() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(config_text_without_env(dir.path()).unwrap(), None);
    }
}
