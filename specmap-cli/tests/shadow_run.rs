use serde_json::Value;
use specmap_test_utilities::{Sandbox, SandboxOptions};

const SHELF_ITEM: &str = "app/models/shelf_item.rb";

fn changed_sandbox() -> Sandbox {
    let sandbox = Sandbox::create(SandboxOptions::default());
    sandbox.record();
    sandbox.write(SHELF_ITEM, &(sandbox.read(SHELF_ITEM) + "\n# change\n"));
    sandbox
}

fn shadow_document(sandbox: &Sandbox) -> Value {
    let result = sandbox.cli(&["run", "--shadow", "--json"]);
    assert_eq!(result.exit_code, 0);
    serde_json::from_str(result.stdout.trim()).unwrap()
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr7_shadow_run_executes_every_spec() {
    let document = shadow_document(&changed_sandbox());
    assert_eq!(document["ran"].as_array().unwrap().len(), document["total"]);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr7_shadow_run_reports_the_specs_selection_would_skip() {
    let sandbox = changed_sandbox();
    let planned = sandbox.selection();
    let document = shadow_document(&sandbox);
    assert_eq!(document["shadow"]["wouldSkip"], planned["skipped"]);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr7_shadow_run_reports_no_miss_when_nothing_skipped_fails() {
    let document = shadow_document(&changed_sandbox());
    assert_eq!(document["shadow"]["missed"], serde_json::json!([]));
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr7_shadow_run_says_how_many_specs_it_would_have_skipped() {
    let result = changed_sandbox().cli(&["run", "--shadow"]);
    assert!(
        result
            .stdout
            .contains("shadow: selection would have skipped")
    );
}
