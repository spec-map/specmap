use serde::Serialize;
use specmap_core::selection::verdict;
use specmap_core::types::{Selection, SelectionReason, TestMap};
use std::collections::BTreeMap;

use crate::map_store::SavePlan;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct InitReport {
    pub path: String,
    pub overwritten: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MapCountsReport {
    pub specs: usize,
    pub boot_files: usize,
    pub failing: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordReport {
    pub spec_files: usize,
    pub map: MapCountsReport,
    pub failed: Vec<String>,
    pub exit_code: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlanReport {
    pub verdict: String,
    pub total: usize,
    pub order: Vec<String>,
    #[serde(flatten)]
    pub selection: Selection,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RunReport {
    pub verdict: String,
    pub total: usize,
    pub full: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full_reason: Option<String>,
    pub selected: BTreeMap<String, Vec<SelectionReason>>,
    pub ran: Vec<String>,
    pub failed: Vec<String>,
    pub exit_code: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shadow: Option<ShadowReport>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShadowReport {
    pub would_skip: Vec<String>,
    pub missed: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InitDryReport {
    pub dry_run: bool,
    pub path: String,
    pub overwritten: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordDryReport {
    pub dry_run: bool,
    pub spec_files: usize,
    pub command: Vec<String>,
    pub writes: Vec<String>,
    pub removes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RunDryReport {
    pub dry_run: bool,
    pub verdict: String,
    pub total: usize,
    pub full: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full_reason: Option<String>,
    pub selected: BTreeMap<String, Vec<SelectionReason>>,
    pub command: Option<Vec<String>>,
    pub writes: Vec<String>,
    pub removes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanDryReport {
    pub dry_run: bool,
    pub verdict: String,
    pub total: usize,
    pub order: Vec<String>,
    #[serde(flatten)]
    pub selection: Selection,
}

pub fn nothing_to_save() -> SavePlan {
    SavePlan::default()
}

pub fn init_report(path: &str, overwritten: bool) -> InitReport {
    InitReport {
        path: path.to_string(),
        overwritten,
    }
}

pub fn record_report(spec_files: usize, test_map: &TestMap, exit_code: i32) -> RecordReport {
    RecordReport {
        spec_files,
        map: MapCountsReport {
            specs: test_map.specs.len(),
            boot_files: test_map.root.len(),
            failing: test_map.failed.len(),
        },
        failed: test_map.failed.clone(),
        exit_code,
    }
}

pub fn record_summary(report: &RecordReport) -> String {
    format!(
        "map: {} specs, {} boot files, {} failing",
        report.map.specs, report.map.boot_files, report.map.failing
    )
}

pub fn plan_report(total: usize, selection: &Selection, order: &[String]) -> PlanReport {
    PlanReport {
        verdict: verdict(selection, total),
        total,
        order: order.to_vec(),
        selection: selection.clone(),
    }
}

pub fn run_report(
    total: usize,
    selection: &Selection,
    ran: &[String],
    failed: &[String],
    exit_code: i32,
) -> RunReport {
    RunReport {
        verdict: verdict(selection, total),
        total,
        full: selection.full,
        full_reason: selection.full_reason.clone(),
        selected: selection.selected.clone(),
        ran: ran.to_vec(),
        failed: failed.to_vec(),
        exit_code,
        shadow: None,
    }
}

pub fn shadow_report(selection: &Selection, failed: &[String]) -> ShadowReport {
    ShadowReport {
        would_skip: selection.skipped.clone(),
        missed: selection
            .skipped
            .iter()
            .filter(|spec| failed.contains(spec))
            .cloned()
            .collect(),
    }
}

pub fn shadow_lines(report: &ShadowReport, total: usize) -> Vec<String> {
    let mut lines = vec![format!(
        "shadow: selection would have skipped {} of {total} specs, {} of them failed",
        report.would_skip.len(),
        report.missed.len()
    )];
    lines.extend(
        report
            .missed
            .iter()
            .map(|spec| format!("shadow: missed {spec}")),
    );
    lines
}

pub fn init_dry_report(path: &str, overwritten: bool) -> InitDryReport {
    InitDryReport {
        dry_run: true,
        path: path.to_string(),
        overwritten,
    }
}

pub fn init_dry_line(report: &InitDryReport) -> String {
    let replacing = if report.overwritten {
        " (replacing the existing file)"
    } else {
        ""
    };
    format!("would write {}{}", report.path, replacing)
}

fn write_paths(save: &SavePlan) -> Vec<String> {
    save.writes.iter().map(|write| write.path.clone()).collect()
}

pub fn record_dry_report(
    spec_files: usize,
    command: &[String],
    save: &SavePlan,
) -> RecordDryReport {
    RecordDryReport {
        dry_run: true,
        spec_files,
        command: command.to_vec(),
        writes: write_paths(save),
        removes: save.removes.clone(),
    }
}

pub fn run_dry_report(
    total: usize,
    selection: &Selection,
    command: Option<&[String]>,
    save: &SavePlan,
) -> RunDryReport {
    RunDryReport {
        dry_run: true,
        verdict: verdict(selection, total),
        total,
        full: selection.full,
        full_reason: selection.full_reason.clone(),
        selected: selection.selected.clone(),
        command: command.map(<[String]>::to_vec),
        writes: write_paths(save),
        removes: save.removes.clone(),
    }
}

pub fn plan_dry_report(total: usize, selection: &Selection, order: &[String]) -> PlanDryReport {
    PlanDryReport {
        dry_run: true,
        verdict: verdict(selection, total),
        total,
        order: order.to_vec(),
        selection: selection.clone(),
    }
}

pub fn save_lines(save: &SavePlan) -> Vec<String> {
    let writes = save.writes.iter().map(|write| {
        let verb = if write.exists { "replace" } else { "create" };
        format!("would {} {}", verb, write.path)
    });
    let removes = save
        .removes
        .iter()
        .map(|path| format!("would delete {path}"));
    writes.chain(removes).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map_store::PlannedWrite;
    use serde_json::json;
    use specmap_core::types::MAP_VERSION;

    fn test_map() -> TestMap {
        TestMap {
            version: MAP_VERSION,
            created_at: "2026-11-30T00:00:00.000Z".to_string(),
            ruby_version: Some("4.0.10".to_string()),
            inventory: BTreeMap::from([("a.rb".to_string(), "h1".to_string())]),
            root: vec!["boot.rb".to_string(), "config.rb".to_string()],
            specs: BTreeMap::from([
                ("spec/a_spec.rb".to_string(), vec!["a.rb".to_string()]),
                ("spec/b_spec.rb".to_string(), vec!["b.rb".to_string()]),
            ]),
            indirect_dependencies: BTreeMap::new(),
            failed: vec!["spec/b_spec.rb".to_string()],
            registries: BTreeMap::new(),
            history: vec![],
        }
    }

    fn partial() -> Selection {
        Selection {
            full: false,
            full_reason: None,
            selected: BTreeMap::from([(
                "spec/a_spec.rb".to_string(),
                vec![SelectionReason::DependencyChanged {
                    files: vec!["a.rb".to_string()],
                }],
            )]),
            skipped: vec!["spec/b_spec.rb".to_string()],
            changed_files: vec!["a.rb".to_string()],
        }
    }

    fn full() -> Selection {
        Selection {
            full: true,
            full_reason: Some("no map recorded".to_string()),
            selected: BTreeMap::from([(
                "spec/a_spec.rb".to_string(),
                vec![SelectionReason::FullRun {
                    why: "no map recorded".to_string(),
                }],
            )]),
            skipped: vec![],
            changed_files: vec![],
        }
    }

    fn save() -> SavePlan {
        SavePlan {
            writes: vec![
                PlannedWrite {
                    path: ".specmap/map/".to_string(),
                    exists: false,
                },
                PlannedWrite {
                    path: ".specmap/traces/".to_string(),
                    exists: true,
                },
            ],
            removes: vec![".specmap/baseline.json".to_string()],
        }
    }

    fn strings(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn init_report_is_the_path_and_whether_a_config_was_replaced() {
        let value = serde_json::to_value(init_report("/p/specmap.yml", true)).unwrap();

        assert_eq!(
            value,
            json!({ "path": "/p/specmap.yml", "overwritten": true })
        );
    }

    #[test]
    fn record_report_is_the_spec_files_map_counts_failures_and_exit_code() {
        let value = serde_json::to_value(record_report(3, &test_map(), 1)).unwrap();

        assert_eq!(
            value,
            json!({
                "specFiles": 3,
                "map": { "specs": 2, "bootFiles": 2, "failing": 1 },
                "failed": ["spec/b_spec.rb"],
                "exitCode": 1
            })
        );
    }

    #[test]
    fn record_summary_is_the_pretty_line() {
        let summary = record_summary(&record_report(3, &test_map(), 1));

        assert_eq!(summary, "map: 2 specs, 2 boot files, 1 failing");
    }

    #[test]
    fn plan_report_is_the_selection_with_the_total() {
        let value = serde_json::to_value(plan_report(2, &partial(), &strings(&["spec/a_spec.rb"])))
            .unwrap();

        assert_eq!(
            value,
            json!({
                "total": 2,
                "verdict": "running 1 of 2 specs",
                "order": ["spec/a_spec.rb"],
                "full": false,
                "selected": {
                    "spec/a_spec.rb": [{ "kind": "dependency-changed", "files": ["a.rb"] }]
                },
                "skipped": ["spec/b_spec.rb"],
                "changedFiles": ["a.rb"]
            })
        );
    }

    #[test]
    fn run_report_of_a_partial_selection_omits_the_full_reason() {
        let ran = strings(&["spec/a_spec.rb"]);

        let value = serde_json::to_value(run_report(2, &partial(), &ran, &[], 0)).unwrap();

        assert_eq!(
            value,
            json!({
                "total": 2,
                "verdict": "running 1 of 2 specs",
                "full": false,
                "selected": {
                    "spec/a_spec.rb": [{ "kind": "dependency-changed", "files": ["a.rb"] }]
                },
                "ran": ["spec/a_spec.rb"],
                "failed": [],
                "exitCode": 0
            })
        );
    }

    #[test]
    fn run_report_of_a_full_selection_carries_the_full_reason() {
        let ran = strings(&["spec/a_spec.rb"]);

        let value = serde_json::to_value(run_report(2, &full(), &ran, &ran, 1)).unwrap();

        assert_eq!(
            value,
            json!({
                "total": 2,
                "verdict": "running 1 of 2 specs (no map recorded)",
                "full": true,
                "fullReason": "no map recorded",
                "selected": {
                    "spec/a_spec.rb": [{ "kind": "full-run", "why": "no map recorded" }]
                },
                "ran": ["spec/a_spec.rb"],
                "failed": ["spec/a_spec.rb"],
                "exitCode": 1
            })
        );
    }

    #[test]
    fn init_dry_report_is_the_plan_marked_as_a_dry_run() {
        let value = serde_json::to_value(init_dry_report("/p/specmap.yml", true)).unwrap();

        assert_eq!(
            value,
            json!({ "dryRun": true, "path": "/p/specmap.yml", "overwritten": true })
        );
    }

    #[test]
    fn init_dry_line_mentions_replacing_an_existing_file() {
        let line = init_dry_line(&init_dry_report("/p/specmap.yml", true));

        assert_eq!(
            line,
            "would write /p/specmap.yml (replacing the existing file)"
        );
    }

    #[test]
    fn init_dry_line_of_a_new_file_is_plain() {
        let line = init_dry_line(&init_dry_report("/p/specmap.yml", false));

        assert_eq!(line, "would write /p/specmap.yml");
    }

    #[test]
    fn record_dry_report_is_the_command_and_paths_only() {
        let command = strings(&["bundle", "exec", "rspec"]);

        let value = serde_json::to_value(record_dry_report(3, &command, &save())).unwrap();

        assert_eq!(
            value,
            json!({
                "dryRun": true,
                "specFiles": 3,
                "command": ["bundle", "exec", "rspec"],
                "writes": [".specmap/map/", ".specmap/traces/"],
                "removes": [".specmap/baseline.json"]
            })
        );
    }

    #[test]
    fn run_dry_report_is_the_selection_command_and_paths() {
        let command = strings(&["bundle"]);

        let value =
            serde_json::to_value(run_dry_report(2, &full(), Some(&command), &save())).unwrap();

        assert_eq!(
            value,
            json!({
                "dryRun": true,
                "total": 2,
                "verdict": "running 1 of 2 specs (no map recorded)",
                "full": true,
                "fullReason": "no map recorded",
                "selected": {
                    "spec/a_spec.rb": [{ "kind": "full-run", "why": "no map recorded" }]
                },
                "command": ["bundle"],
                "writes": [".specmap/map/", ".specmap/traces/"],
                "removes": [".specmap/baseline.json"]
            })
        );
    }

    #[test]
    fn run_dry_report_with_nothing_affected_has_no_command_and_no_paths() {
        let value =
            serde_json::to_value(run_dry_report(2, &partial(), None, &nothing_to_save())).unwrap();

        assert_eq!(
            value,
            json!({
                "dryRun": true,
                "total": 2,
                "verdict": "running 1 of 2 specs",
                "full": false,
                "selected": {
                    "spec/a_spec.rb": [{ "kind": "dependency-changed", "files": ["a.rb"] }]
                },
                "command": null,
                "writes": [],
                "removes": []
            })
        );
    }

    #[test]
    fn plan_dry_report_is_the_plan_document_marked_as_a_dry_run() {
        let value = serde_json::to_value(plan_dry_report(
            2,
            &partial(),
            &strings(&["spec/a_spec.rb"]),
        ))
        .unwrap();

        assert_eq!(
            value,
            json!({
                "dryRun": true,
                "total": 2,
                "verdict": "running 1 of 2 specs",
                "order": ["spec/a_spec.rb"],
                "full": false,
                "selected": {
                    "spec/a_spec.rb": [{ "kind": "dependency-changed", "files": ["a.rb"] }]
                },
                "skipped": ["spec/b_spec.rb"],
                "changedFiles": ["a.rb"]
            })
        );
    }

    #[test]
    fn save_lines_is_a_would_line_per_write_and_delete() {
        assert_eq!(
            save_lines(&save()),
            strings(&[
                "would create .specmap/map/",
                "would replace .specmap/traces/",
                "would delete .specmap/baseline.json",
            ])
        );
    }

    #[test]
    fn shadow_report_lists_the_skipped_specs() {
        let report = shadow_report(&partial(), &[]);
        assert_eq!(report.would_skip, strings(&["spec/b_spec.rb"]));
    }

    #[test]
    fn shadow_report_flags_a_skipped_spec_that_failed() {
        let report = shadow_report(&partial(), &strings(&["spec/b_spec.rb"]));
        assert_eq!(report.missed, strings(&["spec/b_spec.rb"]));
    }

    #[test]
    fn shadow_report_ignores_a_selected_spec_that_failed() {
        let report = shadow_report(&partial(), &strings(&["spec/a_spec.rb"]));
        assert!(report.missed.is_empty());
    }

    #[test]
    fn shadow_report_of_a_full_selection_skips_nothing() {
        let report = shadow_report(&full(), &strings(&["spec/a_spec.rb"]));
        assert!(report.would_skip.is_empty());
    }

    #[test]
    fn shadow_lines_summarise_and_name_each_miss() {
        let report = shadow_report(&partial(), &strings(&["spec/b_spec.rb"]));
        assert_eq!(
            shadow_lines(&report, 2),
            strings(&[
                "shadow: selection would have skipped 1 of 2 specs, 1 of them failed",
                "shadow: missed spec/b_spec.rb"
            ])
        );
    }

    #[test]
    fn run_report_has_no_shadow_section_by_default() {
        let report = run_report(2, &partial(), &[], &[], 0);
        assert!(report.shadow.is_none());
    }
}
