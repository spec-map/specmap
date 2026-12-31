mod support_e3;

use serde_json::{Value, json};
use specmap_test_utilities::{Sandbox, SandboxOptions};
use std::collections::BTreeMap;
use std::fs;
use std::sync::{LazyLock, Mutex};
use support_e3::*;

static LAYOUT: Shared = LazyLock::new(|| Mutex::new(Sandbox::create(SandboxOptions::default())));
static NEVER_RUNS: Shared =
    LazyLock::new(|| Mutex::new(Sandbox::create(SandboxOptions::default())));

fn entries(sandbox: &Sandbox, name: &str) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(sandbox.root.join(".specmap").join(name))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

fn map_files(sandbox: &Sandbox) -> BTreeMap<String, String> {
    entries(sandbox, "map")
        .into_iter()
        .map(|name| {
            let text = sandbox.read(&format!(".specmap/map/{name}"));
            (name, text)
        })
        .collect()
}

fn is_trace_name(name: &str) -> bool {
    name.strip_prefix("trace-")
        .and_then(|rest| rest.strip_suffix(".json"))
        .is_some_and(|digits| !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()))
}

fn is_ruby_version(version: &str) -> bool {
    let parts: Vec<&str> = version.split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_digit()))
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn has_meta_json_and_one_file_per_section_and_no_single_file_map() {
    let sandbox = locked(&LAYOUT);
    let mut top: Vec<String> = fs::read_dir(sandbox.root.join(".specmap"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    top.sort();
    assert_eq!(top, vec!["logs", "map", "specmap.yml", "traces"]);
    assert_eq!(
        entries(&sandbox, "map"),
        vec![
            "boot-files.json",
            "dependencies.json",
            "failed.json",
            "fingerprints.json",
            "indirect-dependencies.json",
            "meta.json",
            "registries.json",
        ]
    );
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn records_the_run_in_meta_json_with_counts_that_match_the_data_files() {
    let sandbox = locked(&LAYOUT);
    let map = sandbox.test_map();
    let expected = BTreeMap::from([
        ("fingerprints".to_string(), map.inventory.len()),
        ("boot-files".to_string(), map.root.len()),
        ("dependencies".to_string(), map.specs.len()),
        (
            "indirect-dependencies".to_string(),
            map.indirect_dependencies.len(),
        ),
        ("failed".to_string(), map.failed.len()),
        ("registries".to_string(), map.registries.len()),
    ]);
    assert_eq!(map.meta.version, 8);
    assert_eq!(map.meta.tool_version, env!("CARGO_PKG_VERSION"));
    assert!(is_ruby_version(map.meta.ruby_version.as_deref().unwrap()));
    assert_eq!(map.meta.counts, expected);
    assert_eq!(map.meta.commit, None);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn keeps_the_raw_trace_of_the_last_run() {
    let sandbox = locked(&LAYOUT);
    let traces = entries(&sandbox, "traces");
    let raw: Value =
        serde_json::from_str(&sandbox.read(&format!(".specmap/traces/{}", traces[0]))).unwrap();
    let keys: Vec<String> = raw.as_object().unwrap().keys().cloned().collect();
    assert!(!traces.is_empty());
    assert!(traces.iter().all(|name| is_trace_name(name)));
    assert_eq!(
        missing(
            &keys,
            &[
                "root",
                "specs",
                "indirect_dependencies",
                "failed",
                "ruby_version"
            ]
        ),
        none()
    );
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn records_the_commit_once_the_project_has_one() {
    let sandbox = Sandbox::create(SandboxOptions::default());
    sandbox.git(&["add", "-A"]);
    sandbox.git(&["commit", "-q", "-m", "map"]);
    let head = sandbox.git(&["rev-parse", "HEAD"]);
    sandbox.record();
    assert_eq!(sandbox.test_map().meta.commit, Some(head));
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn runs_every_spec_when_the_ruby_in_use_is_not_the_one_the_map_was_traced_with() {
    let sandbox = locked(&LAYOUT);
    let meta_file = ".specmap/map/meta.json";
    let traced = sandbox.test_map().meta.ruby_version.unwrap();
    let selection = sandbox.with(
        &[meta_file],
        || {
            let mut meta: Value = serde_json::from_str(&sandbox.read(meta_file)).unwrap();
            meta["rubyVersion"] = json!("4.0.9");
            sandbox.write(meta_file, &meta.to_string());
        },
        || sandbox.selection(),
    );
    assert_eq!(selection["full"], true);
    assert_eq!(
        selection["fullReason"],
        format!("Ruby changed: 4.0.9 -> {traced}")
    );
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn leaves_the_map_alone_when_the_app_fails_to_boot() {
    let sandbox = locked(&NEVER_RUNS);
    let before = map_files(&sandbox);
    let environment = sandbox.read("config/environment.rb");
    sandbox.write(
        "config/environment.rb",
        &format!("{environment}\nraise 'boom'\n"),
    );
    let record = sandbox.cli(&["map"]);
    let run = sandbox.cli(&["run"]);
    sandbox.write("config/environment.rb", &environment);

    assert_ne!(record.exit_code, 0);
    assert!(record.stderr.contains("no trace was recorded"));
    assert!(record.stderr.contains("map was left unchanged"));
    assert_ne!(run.exit_code, 0);
    assert_eq!(map_files(&sandbox), before);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn still_selects_only_what_a_change_affects_once_the_app_boots_again() {
    let sandbox = locked(&NEVER_RUNS);
    sandbox.write(
        "lib/feature_flags.rb",
        &format!("{}\n", sandbox.read("lib/feature_flags.rb")),
    );
    let selection = sandbox.selection();
    assert_eq!(selection["full"], false);
    assert!(contains_spec(
        &selected(&selection),
        "spec/lib/feature_flags_spec.rb"
    ));
}
