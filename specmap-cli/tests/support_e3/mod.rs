#![allow(dead_code)]

use serde_json::Value;
use specmap_test_utilities::Sandbox;
use std::sync::{LazyLock, Mutex, MutexGuard};

pub const MANDATORY: [&str; 2] = [
    "spec/config/yaml_files_spec.rb",
    "spec/policies/every_policy_has_a_spec_spec.rb",
];

pub const SHELF_ITEM_DEPENDENTS: [&str; 4] = [
    "spec/models/shelf_spec.rb",
    "spec/services/shelves/add_item_spec.rb",
    "spec/requests/api/shelf_items_spec.rb",
    "spec/preloaders/shelves/items_preloader_spec.rb",
];

pub const VALIDATOR_DEPENDENTS: [&str; 2] = [
    "spec/validators/hex_color_validator_spec.rb",
    "spec/models/exhibit_spec.rb",
];

pub const UNRELATED: [&str; 1] = ["spec/lib/csv_exporter_spec.rb"];

pub const OVERRIDES: &str = "config/local/overrides.yml";
pub const UNUSED_IGNORED: &str = "config/local/unused.yml";

pub const E2E_REASON: &str = "needs Docker, Ruby and Postgres";

pub type Shared = LazyLock<Mutex<Sandbox>>;

pub fn locked(shared: &'static Shared) -> MutexGuard<'static, Sandbox> {
    shared
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

pub fn strings(value: &Value) -> Vec<String> {
    value
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item.as_str().unwrap().to_string())
        .collect()
}

pub fn selected(selection: &Value) -> Vec<String> {
    selection["selected"]
        .as_object()
        .unwrap()
        .keys()
        .cloned()
        .collect()
}

pub fn selected_sorted(selection: &Value) -> Vec<String> {
    let mut names = selected(selection);
    names.sort();
    names
}

pub fn sorted(specs: &[&str]) -> Vec<String> {
    let mut names: Vec<String> = specs.iter().map(|spec| spec.to_string()).collect();
    names.sort();
    names
}

pub fn selected_specs(sandbox: &Sandbox) -> Vec<String> {
    selected(&sandbox.selection())
}

pub fn missing(selected: &[String], expected: &[&str]) -> Vec<String> {
    expected
        .iter()
        .filter(|spec| !selected.iter().any(|name| name == *spec))
        .map(|spec| spec.to_string())
        .collect()
}

pub fn unexpected(selected: &[String], forbidden: &[&str]) -> Vec<String> {
    forbidden
        .iter()
        .filter(|spec| selected.iter().any(|name| name == *spec))
        .map(|spec| spec.to_string())
        .collect()
}

pub fn contains_spec(selected: &[String], spec: &str) -> bool {
    selected.iter().any(|name| name == spec)
}

pub fn has_reason(selection: &Value, spec: &str, reason: &Value) -> bool {
    selection["selected"][spec]
        .as_array()
        .is_some_and(|reasons| reasons.contains(reason))
}

pub fn append_change(sandbox: &Sandbox, file: &str) {
    sandbox.write(file, &format!("{}\n# change\n", sandbox.read(file)));
}

pub fn append_changes(sandbox: &Sandbox, files: &[&str]) {
    for file in files {
        append_change(sandbox, file);
    }
}

pub fn none() -> Vec<String> {
    Vec::new()
}

pub fn break_methods(source: &str) -> String {
    source
        .split('\n')
        .map(|line| {
            let trimmed = line.trim_start();
            if !trimmed.starts_with("def ") {
                return line.to_string();
            }
            if let Some(position) = line.find(" = ") {
                let head = &line[..position];
                if !head.contains('=') {
                    return format!("{head} = raise(\"mutation\")");
                }
            }
            let closed = line
                .trim_end()
                .strip_suffix("end")
                .is_some_and(|before| !before.ends_with(|c: char| c.is_alphanumeric() || c == '_'));
            if closed {
                line.to_string()
            } else {
                format!("{line}\n    raise \"mutation\"")
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn running_line(stdout: &str, selected: Option<usize>) -> bool {
    stdout.lines().any(|line| {
        let Some(rest) = line.strip_prefix("running ") else {
            return false;
        };
        let Some((count, tail)) = rest.split_once(" of ") else {
            return false;
        };
        let counted = count.parse::<usize>().ok();
        let total_ok = tail
            .split_whitespace()
            .next()
            .is_some_and(|total| total.parse::<usize>().is_ok());
        total_ok && counted.is_some() && (selected.is_none() || counted == selected)
    })
}

pub const CONFIG: &str = ".specmap/specmap.yml";

pub fn set_config(sandbox: &Sandbox, key: &str, value: &str) {
    let config = sandbox.read(CONFIG);
    let prefix = format!("{key}: ");
    let has_line = config.lines().any(|line| line.starts_with(&prefix));
    let updated = if has_line {
        config
            .lines()
            .map(|line| {
                if line.starts_with(&prefix) {
                    format!("{key}: {value}")
                } else {
                    line.to_string()
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
            + "\n"
    } else {
        format!("{config}{key}: {value}\n")
    };
    sandbox.write(CONFIG, &updated);
}

pub fn add_env(sandbox: &Sandbox, entries: &str) {
    let config = sandbox.read(CONFIG);
    sandbox.write(
        CONFIG,
        &config.replacen("env:\n", &format!("env:\n{entries}"), 1),
    );
}
