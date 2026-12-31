use serde_json::Value;
use specmap_test_utilities::{Sandbox, SandboxOptions};

const SHELF_ITEM: &str = "app/models/shelf_item.rb";
const CSV_SPEC: &str = "spec/lib/csv_exporter_spec.rb";
const FINGERPRINTS: &str = ".specmap/map/fingerprints.json";

fn changed_sandbox() -> Sandbox {
    let sandbox = Sandbox::create(SandboxOptions::default());
    sandbox.write(SHELF_ITEM, &(sandbox.read(SHELF_ITEM) + "\n# change\n"));
    sandbox
}

fn document(stdout: &str) -> Value {
    serde_json::from_str(stdout.trim()).unwrap()
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr8_untraced_run_executes_the_specs_in_plan_order() {
    let sandbox = changed_sandbox();
    let plan = sandbox.selection();
    let result = sandbox.cli(&["run", "--untraced", "--json"]);
    assert_eq!(document(&result.stdout)["ran"], plan["order"]);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr8_untraced_run_leaves_the_map_unchanged() {
    let sandbox = changed_sandbox();
    let before = sandbox.read_if_present(FINGERPRINTS);
    sandbox.cli(&["run", "--untraced"]);
    assert_eq!(sandbox.read_if_present(FINGERPRINTS), before);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr8_untraced_run_exits_with_the_exit_code_of_the_specs() {
    let sandbox = changed_sandbox();
    sandbox.write(
        CSV_SPEC,
        &(sandbox.read(CSV_SPEC)
            + "\nRSpec.describe 'broken' do\n  it { expect(1).to eq(2) }\nend\n"),
    );
    assert_eq!(sandbox.cli(&["run", "--untraced"]).exit_code, 1);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr8_untraced_dry_run_shows_the_plain_test_command() {
    let result = changed_sandbox().cli(&["run", "--untraced", "--dry-run"]);
    assert!(result.stdout.contains("untraced: bundle exec rspec"));
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr8_untraced_dry_run_has_no_tracer_and_writes_nothing() {
    let result = changed_sandbox().cli(&["run", "--untraced", "--dry-run", "--json"]);
    assert_eq!(document(&result.stdout)["writes"], serde_json::json!([]));
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr8_untraced_cannot_be_combined_with_shadow() {
    let result = changed_sandbox().cli(&["run", "--untraced", "--shadow"]);
    assert_eq!(result.exit_code, 2);
}
