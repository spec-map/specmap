mod support_e2;

use regex::Regex;
use serde_json::json;
use specmap_test_utilities::{Sandbox, SandboxOptions};
use support_e2::{
    FormatMode, ROOT_MODES, RootMode, STATE, StateSnapshot, command_with, failures_of, format_for,
    json_document, no_failures, selected_specs,
};

const FAILING: &str = "spec/cli/always_fails_spec.rb";
const FAILING_SPEC: &str = "RSpec.describe 'always fails' do\n  it { expect(1).to eq(2) }\nend\n";

struct Case {
    mode: RootMode,
    format: FormatMode,
    previous: bool,
    failing: bool,
}

fn name_of(case: &Case) -> String {
    format!(
        "{}, {}, map already there {}, a failing spec {}",
        case.mode.name(),
        case.format.name,
        case.previous,
        case.failing
    )
}

fn cases(json: bool) -> Vec<(String, Case)> {
    ROOT_MODES
        .iter()
        .enumerate()
        .flat_map(|(index, mode)| {
            [false, true].into_iter().flat_map(move |previous| {
                [false, true].into_iter().map(move |failing| Case {
                    mode: *mode,
                    format: format_for(json, index),
                    previous,
                    failing,
                })
            })
        })
        .map(|case| (name_of(&case), case))
        .collect()
}

fn check(sandbox: &Sandbox, snapshot: &StateSnapshot, total: usize, json: bool, case: &Case) {
    snapshot.restore();
    sandbox.remove(FAILING);
    let before = case.previous.then(|| sandbox.test_map().meta.created_at);
    let history = if case.previous {
        sandbox.test_map().meta.history
    } else {
        vec![]
    };
    if !case.previous {
        sandbox.remove(&format!("{STATE}/map"));
    }
    if case.failing {
        sandbox.write(FAILING, FAILING_SPEC);
    }
    let files = total + usize::from(case.failing);

    let result = case
        .mode
        .run(&command_with(&["map"], case.format.flags), &sandbox.root);
    assert_eq!(result.exit_code, i32::from(case.failing));
    let progress = if json { &result.stderr } else { &result.stdout };
    assert!(progress.contains(&format!("mapping {files} spec files...")));
    assert!(
        Regex::new(r"\d+ examples, \d+ failures?")
            .unwrap()
            .is_match(progress)
    );

    let test_map = sandbox.test_map();
    if let Some(before) = before {
        assert_ne!(test_map.meta.created_at, before);
    }
    let mut expected_history = history;
    expected_history.push(json!({
        "at": test_map.meta.created_at,
        "command": "record",
        "commit": null,
        "full": true,
        "ran": files,
        "failed": usize::from(case.failing),
    }));
    assert_eq!(test_map.meta.history, expected_history);
    let expected_failed: Vec<String> = if case.failing {
        vec![FAILING.to_string()]
    } else {
        vec![]
    };
    assert_eq!(test_map.failed, expected_failed);
    let specs = test_map.specs.len();
    let boot_files = test_map.root.len();
    let failing = usize::from(case.failing);
    if json {
        assert_eq!(
            json_document(&result.stdout),
            json!({
                "specFiles": files,
                "map": { "specs": specs, "bootFiles": boot_files, "failing": failing },
                "failed": expected_failed,
                "exitCode": failing,
            })
        );
    } else {
        assert!(result.stdout.contains(&format!(
            "map: {specs} specs, {boot_files} boot files, {failing} failing"
        )));
    }

    let next = sandbox.selection();
    assert_eq!(next["full"], json!(false));
    assert_eq!(next["changedFiles"], json!([]));
    let previously_failed = json!({ "kind": "previously-failed" });
    let reasons_of = |spec: &str| {
        next["selected"][spec]
            .as_array()
            .cloned()
            .unwrap_or_default()
    };
    if case.failing {
        assert!(reasons_of(FAILING).contains(&previously_failed));
    } else {
        let any_failed = selected_specs(&next)
            .iter()
            .any(|spec| reasons_of(spec).contains(&previously_failed));
        assert!(!any_failed);
    }
}

fn map_suite(json: bool) -> Vec<String> {
    let sandbox = Sandbox::create(SandboxOptions::default());
    let snapshot = StateSnapshot::take(&sandbox);
    let total = sandbox.selection()["total"].as_u64().unwrap() as usize;
    failures_of(cases(json), |case| {
        check(&sandbox, &snapshot, total, json, case)
    })
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn map_pretty_records_the_map_in_every_root_mode() {
    assert_eq!(map_suite(false), no_failures());
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn map_json_records_the_map_in_every_root_mode() {
    assert_eq!(map_suite(true), no_failures());
}
