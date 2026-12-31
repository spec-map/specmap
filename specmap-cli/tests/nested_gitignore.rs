mod support_e3;

use serde_json::json;
use specmap_test_utilities::{Sandbox, SandboxOptions};
use std::sync::{LazyLock, Mutex};
use support_e3::*;

const NESTED_GITIGNORE: &str = "config/local/.gitignore";
const OVERRIDES_SPEC: &str = "spec/lib/local_overrides_spec.rb";

static SANDBOX: Shared = LazyLock::new(|| {
    let sandbox = Sandbox::create(SandboxOptions::default());
    sandbox.write(NESTED_GITIGNORE, "*.yml\n");
    sandbox.write(OVERRIDES, "theme: dark\n");
    sandbox.write(UNUSED_IGNORED, "unused: true\n");
    let ignored = sandbox.git(&["check-ignore", OVERRIDES, UNUSED_IGNORED]);
    assert_eq!(ignored, format!("{OVERRIDES}\n{UNUSED_IGNORED}"));
    sandbox.record();
    Mutex::new(sandbox)
});

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn are_hashed_only_when_a_spec_read_them() {
    let sandbox = locked(&SANDBOX);
    let inventory: Vec<String> = sandbox.test_map().inventory.keys().cloned().collect();
    assert!(contains_spec(&inventory, NESTED_GITIGNORE));
    assert!(contains_spec(&inventory, OVERRIDES));
    assert!(!contains_spec(&inventory, UNUSED_IGNORED));
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn changing_one_a_spec_read_selects_that_spec() {
    let sandbox = locked(&SANDBOX);
    let selection = sandbox.with(
        &[OVERRIDES],
        || sandbox.write(OVERRIDES, "theme: light\n"),
        || sandbox.selection(),
    );
    assert_eq!(selection["full"], false);
    assert_eq!(selection["changedFiles"], json!([OVERRIDES]));
    assert!(has_reason(
        &selection,
        OVERRIDES_SPEC,
        &json!({"kind": "dependency-changed", "files": [OVERRIDES]})
    ));
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn changing_one_no_spec_read_selects_nothing() {
    let sandbox = locked(&SANDBOX);
    let selection = sandbox.with(
        &[UNUSED_IGNORED],
        || sandbox.write(UNUSED_IGNORED, "unused: false\n"),
        || sandbox.selection(),
    );
    assert_eq!(selection["changedFiles"], json!([]));
    assert_eq!(selected_sorted(&selection), sorted(&MANDATORY));
}
