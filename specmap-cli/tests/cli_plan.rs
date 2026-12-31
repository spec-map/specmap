mod support_e2;

use serde_json::{Value, json};
use specmap_test_utilities::{Sandbox, SandboxOptions};
use support_e2::{
    FORMAT_MODES, FormatMode, MANDATORY, ROOT_MODES, RootMode, SHELF_ITEM_DEPENDENTS, STATE,
    StateSnapshot, command_with, failures_of, json_document, lines, no_failures, selected_specs,
    sorted, strings,
};

const SHELF_ITEM: &str = "app/models/shelf_item.rb";

#[derive(Clone, Copy)]
enum State {
    NoMap,
    NothingChanged,
    ModelChanged,
}

impl State {
    fn name(self) -> &'static str {
        match self {
            Self::NoMap => "no map",
            Self::NothingChanged => "nothing changed",
            Self::ModelChanged => "a model changed",
        }
    }

    fn arrange(self, sandbox: &Sandbox) {
        match self {
            Self::NoMap => sandbox.remove(&format!("{STATE}/map")),
            Self::NothingChanged => {}
            Self::ModelChanged => {
                sandbox.write(SHELF_ITEM, &(sandbox.read(SHELF_ITEM) + "\n# change\n"))
            }
        }
    }

    fn check(self, selection: &Value, total: usize) {
        match self {
            Self::NoMap => {
                assert_eq!(selection["full"], json!(true));
                assert_eq!(selection["fullReason"], json!("no map recorded"));
                assert_eq!(selected_specs(selection).len(), total);
            }
            Self::NothingChanged => {
                assert_eq!(selection["full"], json!(false));
                assert_eq!(selection["changedFiles"], json!([]));
                assert_eq!(
                    sorted(selected_specs(selection)),
                    sorted(strings(&MANDATORY))
                );
            }
            Self::ModelChanged => {
                assert_eq!(selection["full"], json!(false));
                assert_eq!(selection["changedFiles"], json!([SHELF_ITEM]));
                let selected = selected_specs(selection);
                for spec in SHELF_ITEM_DEPENDENTS.iter().chain(MANDATORY.iter()) {
                    assert!(selected.contains(&spec.to_string()));
                }
                for spec in SHELF_ITEM_DEPENDENTS {
                    let reasons = selection["selected"][spec].as_array().unwrap();
                    assert!(reasons.contains(&json!({
                        "kind": "dependency-changed",
                        "files": [SHELF_ITEM],
                    })));
                }
            }
        }
    }
}

const STATES: [State; 3] = [State::NoMap, State::NothingChanged, State::ModelChanged];

struct Case {
    mode: RootMode,
    format: FormatMode,
    state: State,
}

fn cases() -> Vec<(String, Case)> {
    ROOT_MODES
        .iter()
        .flat_map(|mode| {
            FORMAT_MODES.iter().flat_map(move |format| {
                STATES.iter().map(move |state| Case {
                    mode: *mode,
                    format: *format,
                    state: *state,
                })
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

fn check(sandbox: &Sandbox, snapshot: &StateSnapshot, original: &str, total: usize, case: &Case) {
    snapshot.restore();
    sandbox.write(SHELF_ITEM, original);
    case.state.arrange(sandbox);
    let meta = format!("{STATE}/map/meta.json");
    let before = sandbox.read_if_present(&meta);
    let result = case
        .mode
        .run(&command_with(&["plan"], case.format.flags), &sandbox.root);
    assert_eq!(result.exit_code, 0);
    assert_eq!(sandbox.read_if_present(&meta), before);

    let reference = sandbox.selection();
    case.state.check(&reference, total);
    if case.format.json {
        let printed = json_document(&result.stdout);
        assert_eq!(printed, reference);
        assert_eq!(printed["total"], json!(total));
    } else {
        let order: Vec<String> = serde_json::from_value(reference["order"].clone()).unwrap();
        assert_eq!(lines(&result.stdout), order);
    }
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn plan_reports_the_selection_in_every_root_mode_format_and_state() {
    let sandbox = Sandbox::create(SandboxOptions::default());
    let snapshot = StateSnapshot::take(&sandbox);
    let original = sandbox.read(SHELF_ITEM);
    let total = sandbox.selection()["total"].as_u64().unwrap() as usize;
    let failures = failures_of(cases(), |case| {
        check(&sandbox, &snapshot, &original, total, case)
    });
    assert_eq!(failures, no_failures());
}
