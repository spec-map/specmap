use serde_json::Value;
use specmap_test_utilities::{Sandbox, SandboxOptions};
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use tempfile::TempDir;

const HANGING_RUBY: &str = "#!/bin/sh\nexec sleep 300\n";
const FAILING_RUBY: &str = "#!/bin/sh\nexit 1\n";
fn environment_with_ruby(script: &str) -> (TempDir, BTreeMap<String, String>) {
    let bin = tempfile::tempdir().unwrap();
    let path_to_ruby = bin.path().join("ruby");
    fs::write(&path_to_ruby, script).unwrap();
    fs::set_permissions(&path_to_ruby, fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!(
        "{}:{}",
        bin.path().display(),
        std::env::var("PATH").unwrap()
    );
    (bin, BTreeMap::from([("PATH".to_string(), path)]))
}

fn plan_with_ruby(script: &str) -> Value {
    let sandbox = Sandbox::create(SandboxOptions::default());
    let (_bin, env) = environment_with_ruby(script);
    let result = sandbox.cli_with_env(&["plan", "--json"], &env);
    assert_eq!(result.exit_code, 0);
    serde_json::from_str(result.stdout.trim()).unwrap()
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr2_a_ruby_that_never_answers_runs_every_spec() {
    assert_eq!(plan_with_ruby(HANGING_RUBY)["full"], true);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr2_a_ruby_that_never_answers_gives_the_unknown_ruby_reason() {
    let plan = plan_with_ruby(HANGING_RUBY);
    let reason = plan["fullReason"].as_str().unwrap();
    assert!(reason.starts_with("Ruby in use is unknown"));
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr2_a_ruby_that_fails_runs_every_spec() {
    assert_eq!(plan_with_ruby(FAILING_RUBY)["full"], true);
}

const SHELF_ITEM: &str = "app/models/shelf_item.rb";
const META: &str = ".specmap/map/meta.json";

fn sandbox_with_a_read_only_state_folder() -> (Sandbox, Option<String>) {
    let sandbox = Sandbox::create(SandboxOptions::default());
    sandbox.write(SHELF_ITEM, &(sandbox.read(SHELF_ITEM) + "\n# change\n"));
    let before = sandbox.read_if_present(META);
    let state = sandbox.root.join(".specmap");
    fs::set_permissions(&state, fs::Permissions::from_mode(0o555)).unwrap();
    (sandbox, before)
}

fn make_writable(sandbox: &Sandbox) {
    let state = sandbox.root.join(".specmap");
    fs::set_permissions(&state, fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr1_a_run_that_cannot_save_the_map_fails_instead_of_passing_quietly() {
    let (sandbox, _) = sandbox_with_a_read_only_state_folder();
    let result = sandbox.cli(&["run"]);
    make_writable(&sandbox);
    assert_eq!(result.exit_code, 1);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr1_a_run_that_cannot_save_the_map_leaves_the_old_map_in_place() {
    let (sandbox, before) = sandbox_with_a_read_only_state_folder();
    sandbox.cli(&["run"]);
    make_writable(&sandbox);
    assert_eq!(sandbox.read_if_present(META), before);
}
