use serde_json::Value;
use specmap_test_utilities::{Sandbox, SandboxOptions};

const SHELF_ITEM: &str = "app/models/shelf_item.rb";
const LAST_SHELF_SPEC: &str = "spec/sidekiq/shelves/export_job_spec.rb";

fn changed_sandbox() -> Sandbox {
    let sandbox = Sandbox::create(SandboxOptions::default());
    sandbox.record();
    sandbox.write(SHELF_ITEM, &(sandbox.read(SHELF_ITEM) + "\n# change\n"));
    sandbox.write(
        LAST_SHELF_SPEC,
        &(sandbox.read(LAST_SHELF_SPEC) + "\n# change\n"),
    );
    sandbox
}

fn strings(value: &Value) -> Vec<String> {
    value
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item.as_str().unwrap().to_string())
        .collect()
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr3_plan_lists_a_changed_spec_before_the_specs_of_a_changed_dependency() {
    let plan = changed_sandbox().selection();
    assert_eq!(strings(&plan["order"])[0], LAST_SHELF_SPEC);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr3_plan_order_holds_exactly_the_selected_specs() {
    let plan = changed_sandbox().selection();
    let mut order = strings(&plan["order"]);
    order.sort();
    let selected: Vec<String> = plan["selected"]
        .as_object()
        .unwrap()
        .keys()
        .cloned()
        .collect();
    assert_eq!(order, selected);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr3_run_executes_the_specs_in_plan_order() {
    let sandbox = changed_sandbox();
    let plan = sandbox.selection();
    let result = sandbox.cli(&["run", "--json"]);
    let document: Value = serde_json::from_str(result.stdout.trim()).unwrap();
    assert_eq!(document["ran"], plan["order"]);
}
