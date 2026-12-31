mod support_e2;

use regex::Regex;
use serde_json::{Value, json};
use specmap_test_utilities::{Sandbox, SandboxOptions};
use support_e2::{
    FormatMode, ROOT_MODES, RootMode, STATE, StateSnapshot, command_with, failures_of, format_for,
    json_document, no_failures, selected_specs,
};

const SHELF_ITEM: &str = "app/models/shelf_item.rb";
const CSV_SPEC: &str = "spec/lib/csv_exporter_spec.rb";
const CONFIG: &str = ".specmap/specmap.yml";
const TOUCHED: [&str; 3] = [SHELF_ITEM, CSV_SPEC, CONFIG];

#[derive(Clone, Copy)]
enum State {
    NoMap,
    NothingChanged,
    NothingChangedAndNoMandatorySpecs,
    ModelChanged,
    ChangedSpecFails,
}

const STATES: [State; 5] = [
    State::NoMap,
    State::NothingChanged,
    State::NothingChangedAndNoMandatorySpecs,
    State::ModelChanged,
    State::ChangedSpecFails,
];

impl State {
    fn name(self) -> &'static str {
        match self {
            Self::NoMap => "no map",
            Self::NothingChanged => "nothing changed",
            Self::NothingChangedAndNoMandatorySpecs => "nothing changed and no mandatory specs",
            Self::ModelChanged => "a model changed",
            Self::ChangedSpecFails => "a changed spec fails",
        }
    }

    fn arrange(self, sandbox: &Sandbox) {
        match self {
            Self::NoMap => sandbox.remove(&format!("{STATE}/map")),
            Self::NothingChanged => {}
            Self::NothingChangedAndNoMandatorySpecs => {
                let pattern = Regex::new(r"(?m)^mandatory_test_globs:\n(?: {2}- .*\n)+").unwrap();
                let rewritten = pattern
                    .replace(&sandbox.read(CONFIG), "mandatory_test_globs: []\n")
                    .into_owned();
                sandbox.write(CONFIG, &rewritten);
            }
            Self::ModelChanged => {
                sandbox.write(SHELF_ITEM, &(sandbox.read(SHELF_ITEM) + "\n# change\n"))
            }
            Self::ChangedSpecFails => sandbox.write(
                CSV_SPEC,
                &(sandbox.read(CSV_SPEC)
                    + "\nRSpec.describe 'broken' do\n  it { expect(1).to eq(2) }\nend\n"),
            ),
        }
    }

    fn exit_code(self) -> i32 {
        i32::from(matches!(self, Self::ChangedSpecFails))
    }

    fn output(self, total: usize, planned: usize) -> String {
        match self {
            Self::NoMap => format!("running {total} of {total} specs (no map recorded)"),
            Self::NothingChangedAndNoMandatorySpecs => {
                format!("no affected specs (0 of {total})")
            }
            _ => format!("running {planned} of {total} specs"),
        }
    }

    fn ran(self) -> bool {
        !matches!(self, Self::NothingChangedAndNoMandatorySpecs)
    }

    fn failed(self) -> Vec<String> {
        match self {
            Self::ChangedSpecFails => vec![CSV_SPEC.to_string()],
            _ => vec![],
        }
    }
}

struct Case {
    mode: RootMode,
    format: FormatMode,
    state: State,
}

fn cases(json: bool) -> Vec<(String, Case)> {
    ROOT_MODES
        .iter()
        .enumerate()
        .flat_map(|(index, mode)| {
            STATES.iter().map(move |state| Case {
                mode: *mode,
                format: format_for(json, index),
                state: *state,
            })
        })
        .map(|case| {
            let name = format!(
                "{}, {}, {}",
                case.mode.name(),
                case.format.name,
                case.state.name()
            );
            (name, case)
        })
        .collect()
}

struct Fixture {
    sandbox: Sandbox,
    snapshot: StateSnapshot,
    originals: Vec<(String, String)>,
    total: usize,
}

fn expected_document(case: &Case, reference: &Value, total: usize) -> Value {
    let state = case.state;
    let ran: Vec<String> = if state.ran() {
        serde_json::from_value(reference["order"].clone()).unwrap()
    } else {
        vec![]
    };
    let mut document = json!({
        "verdict": reference["verdict"],
        "total": total,
        "full": reference["full"],
        "selected": reference["selected"],
        "ran": ran,
        "failed": state.failed(),
        "exitCode": state.exit_code(),
    });
    if let Some(reason) = reference.get("fullReason") {
        document["fullReason"] = reason.clone();
    }
    document
}

fn check(fixture: &Fixture, json: bool, case: &Case) {
    let Fixture {
        sandbox,
        snapshot,
        originals,
        total,
    } = fixture;
    for (file, content) in originals {
        sandbox.write(file, content);
    }
    snapshot.restore();
    let state = case.state;
    state.arrange(sandbox);
    let meta = format!("{STATE}/map/meta.json");
    let before = sandbox.read_if_present(&meta);
    let history = if before.is_some() {
        sandbox.test_map().meta.history
    } else {
        vec![]
    };
    let reference = sandbox.selection();
    let planned = selected_specs(&reference).len();

    let result = case
        .mode
        .run(&command_with(&["run"], case.format.flags), &sandbox.root);
    assert_eq!(result.exit_code, state.exit_code());
    if json {
        if state.ran() {
            assert!(result.stderr.contains(&state.output(*total, planned)));
        }
        assert_eq!(
            json_document(&result.stdout),
            expected_document(case, &reference, *total)
        );
    } else {
        assert!(result.stdout.contains(&state.output(*total, planned)));
    }

    let after = sandbox.read_if_present(&meta);
    if state.ran() {
        assert_ne!(after, before);
    } else {
        assert_eq!(after, before);
    }
    let test_map = sandbox.test_map();
    assert_eq!(test_map.failed, state.failed());
    let expected_history = if state.ran() {
        let mut entries = history;
        entries.push(json!({
            "at": test_map.meta.created_at,
            "command": "run",
            "commit": null,
            "full": before.is_none(),
            "ran": planned,
            "failed": state.failed().len(),
        }));
        entries
    } else {
        history
    };
    assert_eq!(test_map.meta.history, expected_history);

    let next = sandbox.selection();
    assert_eq!(next["full"], json!(false));
    assert_eq!(next["changedFiles"], json!([]));
    for spec in state.failed() {
        let reasons = next["selected"][spec.as_str()].as_array().unwrap();
        assert!(reasons.contains(&json!({ "kind": "previously-failed" })));
    }
}

fn run_suite(json: bool) -> Vec<String> {
    let sandbox = Sandbox::create(SandboxOptions::default());
    let snapshot = StateSnapshot::take(&sandbox);
    let originals = TOUCHED
        .iter()
        .map(|file| (file.to_string(), sandbox.read(file)))
        .collect();
    let total = sandbox.selection()["total"].as_u64().unwrap() as usize;
    let fixture = Fixture {
        sandbox,
        snapshot,
        originals,
        total,
    };
    failures_of(cases(json), |case| check(&fixture, json, case))
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn run_pretty_runs_the_selection_in_every_root_mode_and_state() {
    assert_eq!(run_suite(false), no_failures());
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn run_json_runs_the_selection_in_every_root_mode_and_state() {
    assert_eq!(run_suite(true), no_failures());
}
