mod support_e3;

use serde_json::json;
use specmap_test_utilities::{Sandbox, SandboxOptions};
use support_e3::*;

fn sandbox() -> Sandbox {
    Sandbox::create(SandboxOptions::default())
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn runs_the_affected_specs_and_then_selects_only_the_mandatory_specs() {
    let sandbox = sandbox();
    let file = "app/models/shelf_item.rb";
    let after = sandbox.with(
        &[file],
        || append_change(&sandbox, file),
        || {
            let result = sandbox.cli(&["run"]);
            (result, sandbox.selection())
        },
    );
    assert_eq!(after.0.exit_code, 0);
    assert!(running_line(&after.0.stdout, None));
    assert_eq!(after.1["changedFiles"], json!([]));
    assert_eq!(selected_sorted(&after.1), sorted(&MANDATORY));
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn keeps_failing_specs_selected_until_they_pass() {
    let sandbox = sandbox();
    let file = "app/models/shelf_item.rb";
    let original = sandbox.read(file);
    let outcome = sandbox.with(
        &[file],
        || sandbox.write(file, &break_methods(&original)),
        || {
            let failing = sandbox.cli(&["run"]);
            let still_broken = sandbox.selection();
            sandbox.write(file, &original);
            let fixed = sandbox.selection();
            let passing = sandbox.cli(&["run"]);
            let cleared = sandbox.selection();
            (failing, still_broken, fixed, passing, cleared)
        },
    );
    let (failing, still_broken, fixed, passing, cleared) = outcome;
    assert_ne!(failing.exit_code, 0);
    assert_eq!(still_broken["changedFiles"], json!([]));
    assert!(has_reason(
        &still_broken,
        "spec/models/shelf_spec.rb",
        &json!({"kind": "previously-failed"})
    ));
    assert!(has_reason(
        &still_broken,
        "spec/requests/api/shelf_items_spec.rb",
        &json!({"kind": "previously-failed"})
    ));
    assert!(contains_spec(
        &selected(&fixed),
        "spec/models/shelf_spec.rb"
    ));
    assert_eq!(passing.exit_code, 0);
    assert_eq!(selected_sorted(&cleared), sorted(&MANDATORY));
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn picks_up_a_new_spec_once_and_then_stops_selecting_it() {
    let sandbox = sandbox();
    let file = "spec/lib/added_spec.rb";
    let outcome = sandbox.with(
        &[file],
        || {
            sandbox.write(
                file,
                "RSpec.describe \"added\" do\n  it { expect(1).to eq(1) }\nend\n",
            )
        },
        || {
            let before = sandbox.selection();
            let result = sandbox.cli(&["run"]);
            (before, result, sandbox.selection())
        },
    );
    let (before, result, after) = outcome;
    assert!(has_reason(&before, file, &json!({"kind": "new-spec"})));
    assert_eq!(result.exit_code, 0);
    assert!(!contains_spec(&selected(&after), file));
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_deleted_spec_disappears_from_the_map_after_a_run() {
    let sandbox = sandbox();
    let file = "spec/lib/csv_exporter_spec.rb";
    let outcome = sandbox.with(
        &[file],
        || sandbox.remove(file),
        || (sandbox.cli(&["run"]), sandbox.selection()),
    );
    let (result, after) = outcome;
    assert_eq!(result.exit_code, 0);
    assert!(!contains_spec(&selected(&after), file));
    assert!(!after["skipped"].as_array().unwrap().contains(&json!(file)));
    assert_eq!(after["full"], false);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_global_change_runs_everything_and_the_next_selection_is_clean() {
    let sandbox = sandbox();
    let file = "db/schema.rb";
    let outcome = sandbox.with(
        &[file],
        || append_change(&sandbox, file),
        || (sandbox.cli(&["run"]), sandbox.selection()),
    );
    let (result, after) = outcome;
    assert_eq!(result.exit_code, 0);
    assert!(
        result
            .stdout
            .contains("full-run file changed: db/schema.rb")
    );
    assert_eq!(after["full"], false);
    assert_eq!(selected_sorted(&after), sorted(&MANDATORY));
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_run_with_only_mandatory_specs_left_still_succeeds() {
    let sandbox = sandbox();
    let result = sandbox.cli(&["run"]);
    assert_eq!(result.exit_code, 0);
    assert!(running_line(&result.stdout, Some(2)));
}
