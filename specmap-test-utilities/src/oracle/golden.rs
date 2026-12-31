use super::{GoldenCase, golden_cases};
use crate::{Sandbox, SandboxOptions};
use serde_json::Value;
use std::panic::{AssertUnwindSafe, catch_unwind};

pub fn selected_specs(selection: &Value) -> Vec<String> {
    selection["selected"]
        .as_object()
        .unwrap()
        .keys()
        .cloned()
        .collect()
}

fn panic_text(payload: Box<dyn std::any::Any + Send>) -> String {
    payload
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| payload.downcast_ref::<&str>().map(|text| text.to_string()))
        .unwrap_or_else(|| "panicked".to_string())
}

pub fn failures_of<T>(cases: Vec<(String, T)>, mut check: impl FnMut(&T)) -> Vec<String> {
    cases
        .into_iter()
        .filter_map(|(name, case)| {
            catch_unwind(AssertUnwindSafe(|| check(&case)))
                .err()
                .map(|payload| format!("{name}: {}", panic_text(payload)))
        })
        .collect()
}

fn check_golden_case(
    sandbox: &Sandbox,
    case: &GoldenCase,
    selection_of: &dyn Fn(&Sandbox) -> Value,
) {
    let files: Vec<&str> = case.change.iter().map(|(file, _)| file.as_str()).collect();
    let selection = sandbox.with(
        &files,
        || {
            for (file, text) in &case.change {
                let existing = sandbox.read_if_present(file).unwrap_or_default();
                sandbox.write(file, &(existing + text));
            }
        },
        || selection_of(sandbox),
    );
    if case.full {
        assert_eq!(selection["full"], Value::Bool(true));
        return;
    }
    assert_eq!(
        (selection["full"].clone(), selection["fullReason"].clone()),
        (Value::Bool(false), Value::Null)
    );
    let selected = selected_specs(&selection);
    let missing: Vec<&String> = case
        .must
        .iter()
        .filter(|spec| !selected.contains(spec))
        .collect();
    assert_eq!(missing, Vec::<&String>::new());
    let unexpected: Vec<&String> = case
        .must_not
        .iter()
        .filter(|spec| selected.contains(spec))
        .collect();
    assert_eq!(unexpected, Vec::<&String>::new());
}

pub fn golden_failures_with(
    sandbox: &Sandbox,
    selection_of: &dyn Fn(&Sandbox) -> Value,
) -> Vec<String> {
    let cases = golden_cases()
        .into_iter()
        .map(|case| (case.name.clone(), case))
        .collect();
    failures_of(cases, |case| check_golden_case(sandbox, case, selection_of))
}

pub fn golden_failures(workers: usize) -> Vec<String> {
    let sandbox = Sandbox::create(SandboxOptions {
        workers,
        ..Default::default()
    });
    golden_failures_with(&sandbox, &|sandbox| sandbox.selection())
}
