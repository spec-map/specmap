mod support_e3;

use serde_json::json;
use specmap_test_utilities::{Sandbox, SandboxOptions};
use std::fs;
use support_e3::*;

const SHELF_ITEM: &str = "app/models/shelf_item.rb";

fn sandbox() -> Sandbox {
    Sandbox::create(SandboxOptions::default())
}

fn without_version(sandbox: &Sandbox) {
    let config = sandbox.read(CONFIG);
    sandbox.write(CONFIG, &config.replacen("version: 1\n", "", 1));
}

fn refuses_a_config_without_a_version(command: &[&str]) {
    let sandbox = sandbox();
    without_version(&sandbox);
    let result = sandbox.cli(command);
    assert_eq!(result.exit_code, 1);
    assert!(result.stderr.contains(
        "specmap.yml: no \"version\" key, so this file is older than config version 1. Since then: "
    ));
    assert!(
        result
            .stderr
            .contains("Update the file, then set \"version: 1\"")
    );
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn version_a_config_without_one_is_refused_by_map() {
    refuses_a_config_without_a_version(&["map"]);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn version_a_config_without_one_is_refused_by_run() {
    refuses_a_config_without_a_version(&["run"]);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn version_a_config_without_one_is_refused_by_plan() {
    refuses_a_config_without_a_version(&["plan"]);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn version_a_config_without_one_is_refused_by_a_dry_run_plan() {
    refuses_a_config_without_a_version(&["plan", "--dry-run"]);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn version_a_config_newer_than_specmap_reads_is_refused() {
    let sandbox = sandbox();
    set_config(&sandbox, "version", "2");
    let result = sandbox.cli(&["plan"]);
    assert_eq!(result.exit_code, 1);
    assert!(
        result
            .stderr
            .contains("config version 2 is newer than this specmap reads (1): upgrade specmap")
    );
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn state_dir_a_config_that_still_sets_it_is_refused_and_nothing_is_written() {
    let sandbox = sandbox();
    set_config(&sandbox, "state_dir", ".specmap-state");
    let result = sandbox.cli(&["map"]);
    let entries: Vec<String> = fs::read_dir(&sandbox.root)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(result.exit_code, 1);
    assert!(
        result
            .stderr
            .contains("specmap.yml: \"state_dir\" is no longer a setting")
    );
    assert!(!entries.contains(&".specmap-state".to_string()));
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn ignore_globs_a_change_to_an_ignored_file_selects_nothing() {
    let sandbox = sandbox();
    append_change(&sandbox, SHELF_ITEM);
    let counted = sandbox.selection();
    assert_eq!(counted["changedFiles"], json!([SHELF_ITEM]));
    assert_eq!(missing(&selected(&counted), &SHELF_ITEM_DEPENDENTS), none());

    set_config(
        &sandbox,
        "ignore_globs",
        &format!(
            "[\"**/*.md\", \"docs/**\", \"docker-compose.yml\", \".specmap/specmap.yml\", \"log/**\", \"tmp/**\", \"vendor/**\", \"{SHELF_ITEM}\"]"
        ),
    );
    let ignored = sandbox.selection();
    assert_eq!(ignored["full"], false);
    assert_eq!(ignored["changedFiles"], json!([]));
    assert_eq!(selected_sorted(&ignored), sorted(&MANDATORY));
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn ignore_globs_an_ignored_file_is_never_fingerprinted_so_its_changes_are_invisible() {
    let sandbox = sandbox();
    set_config(
        &sandbox,
        "ignore_globs",
        "[\"**/*.md\", \".specmap/specmap.yml\", \"log/**\", \"tmp/**\", \"vendor/**\", \"notes/**\"]",
    );
    sandbox.write("notes/scratch.txt", "first\n");
    sandbox.write("other/scratch.txt", "first\n");

    let recorded = sandbox.cli(&["map"]);
    let inventory: Vec<String> = sandbox.test_map().inventory.keys().cloned().collect();
    assert_eq!(recorded.exit_code, 0);
    assert!(contains_spec(&inventory, "other/scratch.txt"));
    assert!(!contains_spec(&inventory, "notes/scratch.txt"));

    sandbox.write("notes/scratch.txt", "second\n");
    sandbox.write("other/scratch.txt", "second\n");
    assert_eq!(
        sandbox.selection()["changedFiles"],
        json!(["other/scratch.txt"])
    );
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_change_to_specmap_yml_selects_everything_because_the_env_it_sets_reaches_the_specs() {
    let sandbox = sandbox();
    let spec = "spec/lib/billing_mode_spec.rb";
    let with_mode = |mode: &str| {
        let kept: String = sandbox
            .read(CONFIG)
            .lines()
            .filter(|line| !line.starts_with("  BILLING_MODE: "))
            .map(|line| format!("{line}\n"))
            .collect();
        sandbox.write(
            CONFIG,
            &kept.replacen("env:\n", &format!("env:\n  BILLING_MODE: {mode}\n"), 1),
        );
    };
    set_config(
        &sandbox,
        "ignore_globs",
        "[\"**/*.md\", \"docs/**\", \"log/**\", \"tmp/**\", \"vendor/**\"]",
    );
    with_mode("live");
    sandbox.write(
        spec,
        "RSpec.describe \"billing mode\" do\n  it { expect(ENV.fetch(\"BILLING_MODE\")).to eq(\"live\") }\nend\n",
    );
    let recorded = sandbox.cli(&["map"]);
    assert_eq!(recorded.exit_code, 0);

    with_mode("sandbox");
    let selection = sandbox.selection();
    assert_eq!(selection["changedFiles"], json!([CONFIG]));
    assert_eq!(selection["full"], true);
    assert_eq!(
        selection["fullReason"],
        "full-run file changed: .specmap/specmap.yml"
    );
    assert!(contains_spec(&selected(&selection), spec));

    let run = sandbox.cli(&["run"]);
    assert_eq!(run.exit_code, 1);
    assert_eq!(sandbox.test_map().failed, vec![spec.to_string()]);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn env_rubyopt_and_rubylib_set_there_reach_the_specs_along_with_the_tracer() {
    let sandbox = sandbox();
    add_env(
        &sandbox,
        "  RUBYOPT: \"-W0\"\n  RUBYLIB: \"lib/extra_load_path\"\n",
    );
    sandbox.write(
        "spec/lib/ruby_env_spec.rb",
        &[
            "RSpec.describe \"ruby env\" do",
            "  it { expect(ENV.fetch(\"RUBYOPT\").split).to include(\"-W0\", \"-rspecmap/tracer_entry\") }",
            "  it { expect(ENV.fetch(\"RUBYLIB\").split(\":\")).to include(\"lib/extra_load_path\") }",
            "end",
            "",
        ]
        .join("\n"),
    );
    let recorded = sandbox.cli(&["map"]);
    assert_eq!(recorded.exit_code, 0);
    assert_eq!(sandbox.test_map().failed, none());
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_trace_file_cut_short_makes_map_fail_naming_the_file_and_keeps_the_map() {
    let sandbox = sandbox();
    let meta = sandbox.read(".specmap/map/meta.json");
    sandbox.write(
        "cut_trace.sh",
        "mkdir -p \"$SPECMAP_TRACE_DIR\"\nprintf '{\"root\": [' > \"$SPECMAP_TRACE_DIR/trace-1.json\"\nexit 1\n",
    );
    set_config(&sandbox, "test_command", "[\"sh\", \"cut_trace.sh\"]");
    let result = sandbox.cli(&["map"]);
    assert_eq!(result.exit_code, 1);
    assert!(
        result
            .stderr
            .contains("the trace file trace-1.json is not valid JSON")
    );
    assert_eq!(sandbox.read(".specmap/map/meta.json"), meta);
}
