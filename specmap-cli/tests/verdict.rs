use serde_json::Value;
use specmap_test_utilities::{Sandbox, SandboxOptions};

const SHELF_ITEM: &str = "app/models/shelf_item.rb";

fn sandbox_without_map() -> Sandbox {
    let sandbox = Sandbox::create(SandboxOptions::default());
    sandbox.remove(".specmap/map");
    sandbox
}

fn sandbox_with_change() -> Sandbox {
    let sandbox = Sandbox::create(SandboxOptions::default());
    sandbox.record();
    sandbox.write(SHELF_ITEM, &(sandbox.read(SHELF_ITEM) + "\n# change\n"));
    sandbox
}

fn sandbox_with_nothing_changed() -> Sandbox {
    let sandbox = Sandbox::create(SandboxOptions::default());
    sandbox.record();
    sandbox
}

fn document(stdout: &str) -> Value {
    serde_json::from_str(stdout.trim()).unwrap()
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr2_plan_prints_why_everything_runs_when_there_is_no_map() {
    let result = sandbox_without_map().cli(&["plan"]);
    assert!(result.stderr.contains("(no map recorded)"));
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr2_plan_keeps_stdout_to_one_spec_per_line() {
    let result = sandbox_with_change().cli(&["plan"]);
    assert!(result.stdout.lines().all(|line| line.ends_with("_spec.rb")));
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr2_plan_json_carries_the_verdict() {
    let result = sandbox_without_map().cli(&["plan", "--json"]);
    let verdict = document(&result.stdout)["verdict"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(verdict.ends_with("specs (no map recorded)"));
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr2_plan_and_run_give_the_same_verdict_for_a_partial_selection() {
    let sandbox = sandbox_with_change();
    let planned = document(&sandbox.cli(&["plan", "--json"]).stdout);
    let ran = document(&sandbox.cli(&["run", "--json"]).stdout);
    assert_eq!(planned["verdict"], ran["verdict"]);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr3_run_prints_the_same_verdict_as_its_report() {
    let result = sandbox_with_change().cli(&["run", "--json"]);
    let verdict = document(&result.stdout)["verdict"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(result.stderr.contains(&verdict));
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr3_run_counts_only_the_mandatory_specs_when_nothing_changed() {
    let sandbox = sandbox_with_nothing_changed();
    let planned = document(&sandbox.cli(&["plan", "--json"]).stdout);
    let selected = planned["selected"].as_object().unwrap().len();
    let ran = document(&sandbox.cli(&["run", "--json"]).stdout);
    assert_eq!(
        ran["verdict"],
        format!("running {selected} of {} specs", planned["total"])
    );
}
