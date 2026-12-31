use crate::ruby_version::compare_versions;
use crate::types::{
    FileLists, HistoryCommand, HistoryEntry, Inventory, MAP_VERSION, Registries, TestMap,
    TracePayload,
};
use chrono::Utc;
use std::cmp::Ordering;
use std::collections::{BTreeSet, HashSet};

pub const HISTORY_LIMIT: usize = 50;

fn unique_in_order<'a>(files: impl Iterator<Item = &'a String>) -> Vec<String> {
    let mut seen = HashSet::new();
    files
        .filter(|file| seen.insert(file.as_str()))
        .cloned()
        .collect()
}

pub fn files_in_trace(trace: &TracePayload) -> Vec<String> {
    unique_in_order(
        trace
            .root
            .iter()
            .chain(trace.specs.values().flatten())
            .chain(trace.indirect_dependencies.keys())
            .chain(trace.indirect_dependencies.values().flatten()),
    )
}

pub fn files_in_map(test_map: &TestMap) -> Vec<String> {
    unique_in_order(
        test_map
            .root
            .iter()
            .chain(test_map.specs.values().flatten())
            .chain(test_map.indirect_dependencies.keys())
            .chain(test_map.indirect_dependencies.values().flatten()),
    )
}

pub fn specs_without_trace(trace: &TracePayload, specs: &[String]) -> Vec<String> {
    specs
        .iter()
        .filter(|spec| !trace.specs.contains_key(*spec))
        .cloned()
        .collect()
}

fn union(first: &[String], second: &[String]) -> Vec<String> {
    first
        .iter()
        .chain(second)
        .cloned()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

fn lowest_version(current: Option<String>, candidate: Option<&String>) -> Option<String> {
    match (current, candidate) {
        (None, other) => other.cloned(),
        (current, None) => current,
        (Some(current), Some(candidate)) => {
            if compare_versions(&current, candidate) != Ordering::Greater {
                Some(current)
            } else {
                Some(candidate.clone())
            }
        }
    }
}

fn without(files: &[String], left: &HashSet<String>) -> Vec<String> {
    files
        .iter()
        .filter(|file| !left.contains(*file))
        .cloned()
        .collect()
}

fn without_created_files(trace: TracePayload, created: &HashSet<String>) -> TracePayload {
    if created.is_empty() {
        return trace;
    }
    let specs: FileLists = trace
        .specs
        .iter()
        .map(|(spec, files)| (spec.clone(), without(files, created)))
        .collect();
    let mut indirect_dependencies = FileLists::new();
    for (file, targets) in &trace.indirect_dependencies {
        let kept = without(targets, created);
        if !created.contains(file) && !kept.is_empty() {
            indirect_dependencies.insert(file.clone(), kept);
        }
    }
    TracePayload {
        root: without(&trace.root, created),
        specs,
        indirect_dependencies,
        ..trace
    }
}

fn boot_files_owned_by_a_spec(traces: &[TracePayload]) -> HashSet<String> {
    let boot_in_some_process: HashSet<String> = traces
        .iter()
        .flat_map(|trace| {
            let outside: HashSet<String> = trace
                .loaded_outside_specs
                .iter()
                .flatten()
                .cloned()
                .collect();
            without(&trace.root, &outside)
        })
        .collect();
    traces
        .iter()
        .flat_map(|trace| trace.loaded_by_specs.iter().flatten())
        .filter(|file| !boot_in_some_process.contains(*file))
        .cloned()
        .collect()
}

pub fn merge_traces(traces: &[TracePayload]) -> TracePayload {
    let mut merged = TracePayload {
        failed: Some(vec![]),
        ..TracePayload::default()
    };
    for trace in traces {
        merged.root = union(&merged.root, &trace.root);
        merged.failed = Some(union(
            merged.failed.as_deref().unwrap_or_default(),
            trace.failed.as_deref().unwrap_or_default(),
        ));
        merged.ruby_version =
            lowest_version(merged.ruby_version.take(), trace.ruby_version.as_ref());
        if trace.app_booted_before_tracer == Some(true) {
            merged.app_booted_before_tracer = Some(true);
        }
        if trace.rspec_stopped_early == Some(true) {
            merged.rspec_stopped_early = Some(true);
        }
        if merged.rspec_inclusion_filter.is_none()
            && trace
                .rspec_inclusion_filter
                .as_deref()
                .is_some_and(|filter| !filter.is_empty())
        {
            merged.rspec_inclusion_filter = trace.rspec_inclusion_filter.clone();
        }
        if trace.rspec_dry_run == Some(true) {
            merged.rspec_dry_run = Some(true);
        }
        if trace.native_tracer_missing == Some(true) {
            merged.native_tracer_missing = Some(true);
        }
        for (spec, files) in &trace.specs {
            let current = merged
                .specs
                .get(spec)
                .map(Vec::as_slice)
                .unwrap_or_default();
            let next = union(current, files);
            merged.specs.insert(spec.clone(), next);
        }
        for (file, targets) in &trace.indirect_dependencies {
            let current = merged
                .indirect_dependencies
                .get(file)
                .map(Vec::as_slice)
                .unwrap_or_default();
            let next = union(current, targets);
            merged.indirect_dependencies.insert(file.clone(), next);
        }
    }
    let owned = boot_files_owned_by_a_spec(traces);
    merged.root = without(&merged.root, &owned);
    let created: HashSet<String> = traces
        .iter()
        .flat_map(|trace| trace.created.iter().flatten())
        .cloned()
        .collect();
    without_created_files(merged, &created)
}

fn indirect_dependencies_on_non_spec_files(
    sources: &[&FileLists],
    specs: &HashSet<String>,
) -> FileLists {
    let mut result = FileLists::new();
    for source in sources {
        for (file, targets) in *source {
            let non_spec: Vec<String> = targets
                .iter()
                .filter(|target| !specs.contains(*target))
                .cloned()
                .collect();
            let current = result.get(file).map(Vec::as_slice).unwrap_or_default();
            let kept = union(current, &non_spec);
            if !kept.is_empty() {
                result.insert(file.clone(), kept);
            }
        }
    }
    result
}

#[derive(Debug, Clone)]
pub struct UpdateInput {
    pub previous: Option<TestMap>,
    pub trace: TracePayload,
    pub inventory: Inventory,
    pub full_run: bool,
    pub ran: Vec<String>,
    pub failed: Vec<String>,
    pub existing_specs: Vec<String>,
    pub registries: Registries,
    pub command: HistoryCommand,
    pub commit: Option<String>,
}

fn now() -> String {
    Utc::now().format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string()
}

pub fn update_map(input: UpdateInput) -> TestMap {
    let UpdateInput {
        previous,
        trace,
        inventory,
        full_run,
        ran,
        failed,
        existing_specs,
        registries,
        command,
        commit,
    } = input;
    let existing: HashSet<String> = existing_specs.iter().cloned().collect();
    let ran_set: HashSet<String> = ran.iter().cloned().collect();
    let empty = FileLists::new();
    let previous_specs = previous.as_ref().map_or(&empty, |map| &map.specs);

    let mut specs = FileLists::new();
    for (spec, files) in previous_specs {
        if existing.contains(spec) && !ran_set.contains(spec) {
            specs.insert(spec.clone(), files.clone());
        }
    }
    for spec in &ran {
        if existing.contains(spec) {
            let before = previous_specs
                .get(spec)
                .map(Vec::as_slice)
                .unwrap_or_default();
            let traced = trace.specs.get(spec).map(Vec::as_slice).unwrap_or_default();
            specs.insert(spec.clone(), union(before, traced));
        }
    }

    let known_specs: HashSet<String> = existing.union(&ran_set).cloned().collect();
    let previous_indirect = previous
        .as_ref()
        .map_or(&empty, |map| &map.indirect_dependencies);
    let indirect_dependencies = indirect_dependencies_on_non_spec_files(
        &[previous_indirect, &trace.indirect_dependencies],
        &known_specs,
    );

    let kept_failed: Vec<String> = previous
        .iter()
        .flat_map(|map| map.failed.iter())
        .filter(|spec| existing.contains(*spec) && !ran_set.contains(*spec))
        .cloned()
        .collect();
    let failed_now: Vec<String> = failed
        .iter()
        .filter(|spec| existing.contains(*spec))
        .cloned()
        .collect();
    let created_at = now();
    let entry = HistoryEntry {
        at: created_at.clone(),
        command,
        commit,
        full: full_run,
        ran: ran.len(),
        failed: failed_now.len(),
    };
    let root = match &previous {
        Some(map) if !full_run => map.root.clone(),
        _ => trace.root.clone(),
    };
    let mut history = previous.map(|map| map.history).unwrap_or_default();
    history.push(entry);
    let excess = history.len().saturating_sub(HISTORY_LIMIT);
    history.drain(..excess);

    TestMap {
        version: MAP_VERSION,
        created_at,
        ruby_version: trace.ruby_version,
        inventory,
        root,
        specs,
        indirect_dependencies,
        failed: union(&kept_failed, &failed_now),
        registries,
        history,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::selection::dependencies_of;

    fn strs(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    fn lists(entries: &[(&str, &[&str])]) -> FileLists {
        entries
            .iter()
            .map(|(file, targets)| (file.to_string(), strs(targets)))
            .collect()
    }

    fn trace(
        root: &[&str],
        specs: &[(&str, &[&str])],
        indirect: &[(&str, &[&str])],
    ) -> TracePayload {
        TracePayload {
            root: strs(root),
            specs: lists(specs),
            indirect_dependencies: lists(indirect),
            ..TracePayload::default()
        }
    }

    fn empty_trace() -> TracePayload {
        trace(&[], &[], &[])
    }

    #[test]
    fn unions_parallel_worker_traces() {
        let merged = merge_traces(&[
            trace(&["a.rb"], &[("s1", &["x.rb"])], &[("x.rb", &["d.yml"])]),
            trace(
                &["a.rb", "b.rb"],
                &[("s2", &["y.rb"])],
                &[("x.rb", &["e.yml"])],
            ),
        ]);

        assert_eq!(merged.root, strs(&["a.rb", "b.rb"]));
        assert_eq!(
            merged.specs.keys().cloned().collect::<Vec<_>>(),
            strs(&["s1", "s2"])
        );
        assert_eq!(
            merged.indirect_dependencies["x.rb"],
            strs(&["d.yml", "e.yml"])
        );
    }

    fn late(value: Option<bool>) -> TracePayload {
        TracePayload {
            app_booted_before_tracer: value,
            ..empty_trace()
        }
    }

    #[test]
    fn flags_the_merged_trace_when_any_worker_started_after_the_app_booted() {
        let merged = merge_traces(&[late(Some(false)), late(Some(true)), late(None)]);

        assert_eq!(merged.app_booted_before_tracer, Some(true));
    }

    #[test]
    fn leaves_the_late_start_flag_unset_when_no_worker_started_late() {
        let merged = merge_traces(&[late(Some(false)), late(None)]);

        assert_eq!(merged.app_booted_before_tracer, None);
    }

    fn without_native(value: Option<bool>) -> TracePayload {
        TracePayload {
            native_tracer_missing: value,
            ..empty_trace()
        }
    }

    #[test]
    fn flags_the_merged_trace_when_any_worker_could_not_load_the_native_tracer() {
        let merged = merge_traces(&[
            without_native(Some(false)),
            without_native(Some(true)),
            without_native(None),
        ]);

        assert_eq!(merged.native_tracer_missing, Some(true));
    }

    #[test]
    fn leaves_the_native_flag_unset_when_every_worker_loaded_it() {
        let merged = merge_traces(&[without_native(Some(false)), without_native(None)]);

        assert_eq!(merged.native_tracer_missing, None);
    }

    fn stopped(value: bool) -> TracePayload {
        TracePayload {
            rspec_stopped_early: Some(value),
            ..empty_trace()
        }
    }

    #[test]
    fn flags_the_merged_trace_when_any_worker_was_stopped_early() {
        let merged = merge_traces(&[stopped(false), stopped(true)]);

        assert_eq!(merged.rspec_stopped_early, Some(true));
    }

    #[test]
    fn leaves_the_stopped_early_flag_unset_when_every_worker_finished() {
        let merged = merge_traces(&[stopped(false), stopped(false)]);

        assert_eq!(merged.rspec_stopped_early, None);
    }

    fn filtered(filter: Option<&str>) -> TracePayload {
        TracePayload {
            rspec_inclusion_filter: filter.map(str::to_string),
            ..empty_trace()
        }
    }

    #[test]
    fn keeps_the_inclusion_filter_any_worker_ran_with() {
        let merged = merge_traces(&[
            filtered(None),
            filtered(Some("{focus: true}")),
            filtered(None),
        ]);

        assert_eq!(
            merged.rspec_inclusion_filter.as_deref(),
            Some("{focus: true}")
        );
    }

    #[test]
    fn leaves_the_inclusion_filter_unset_when_no_worker_had_one() {
        let merged = merge_traces(&[filtered(None), filtered(None)]);

        assert_eq!(merged.rspec_inclusion_filter, None);
    }

    fn dry(value: bool) -> TracePayload {
        TracePayload {
            rspec_dry_run: Some(value),
            ..empty_trace()
        }
    }

    #[test]
    fn flags_the_merged_trace_when_any_worker_ran_in_dry_run_mode() {
        assert_eq!(
            merge_traces(&[dry(false), dry(true)]).rspec_dry_run,
            Some(true)
        );
    }

    #[test]
    fn leaves_the_dry_run_flag_unset_when_no_worker_ran_in_dry_run_mode() {
        assert_eq!(merge_traces(&[dry(false), dry(false)]).rspec_dry_run, None);
    }

    fn ruby(version: Option<&str>) -> TracePayload {
        TracePayload {
            ruby_version: version.map(str::to_string),
            ..empty_trace()
        }
    }

    #[test]
    fn keeps_the_lowest_ruby_version_so_one_older_worker_is_caught() {
        let merged = merge_traces(&[
            ruby(Some("4.0.10")),
            ruby(Some("4.0.2")),
            ruby(Some("4.1.0")),
        ]);

        assert_eq!(merged.ruby_version.as_deref(), Some("4.0.2"));
    }

    #[test]
    fn keeps_the_only_ruby_version_a_worker_reported() {
        let merged = merge_traces(&[ruby(None), ruby(Some("4.0.10"))]);

        assert_eq!(merged.ruby_version.as_deref(), Some("4.0.10"));
    }

    #[test]
    fn leaves_the_ruby_version_unset_when_no_worker_reported_one() {
        assert_eq!(merge_traces(&[ruby(None)]).ruby_version, None);
    }

    fn with_created() -> TracePayload {
        let first = TracePayload {
            created: Some(strs(&["storage/a.html", "public/assets/manifest.json"])),
            ..trace(
                &["boot.rb", "public/assets/manifest.json"],
                &[
                    ("s1", &["store.rb", "storage/a.html"]),
                    ("s2", &["store.rb"]),
                ],
                &[
                    ("store.rb", &["storage/a.html", "config.yml"]),
                    ("storage/a.html", &["x.rb"]),
                ],
            )
        };
        let second = TracePayload {
            created: Some(strs(&["storage/b.html"])),
            ..trace(
                &["boot.rb"],
                &[("s3", &["store.rb", "storage/a.html", "storage/b.html"])],
                &[("reader.rb", &["storage/b.html"])],
            )
        };
        merge_traces(&[first, second])
    }

    #[test]
    fn leaves_created_files_out_of_the_boot_files() {
        assert_eq!(with_created().root, strs(&["boot.rb"]));
    }

    #[test]
    fn leaves_created_files_out_of_every_spec_whichever_worker_created_them() {
        assert_eq!(
            with_created().specs,
            lists(&[
                ("s1", &["store.rb"]),
                ("s2", &["store.rb"]),
                ("s3", &["store.rb"])
            ])
        );
    }

    #[test]
    fn leaves_created_files_out_of_the_indirect_dependencies_as_source_and_target() {
        assert_eq!(
            with_created().indirect_dependencies,
            lists(&[("store.rb", &["config.yml"])])
        );
    }

    #[test]
    fn does_not_fingerprint_created_files() {
        let mut files = files_in_trace(&with_created());
        files.sort();

        assert_eq!(files, strs(&["boot.rb", "config.yml", "store.rb"]));
    }

    fn owner() -> TracePayload {
        TracePayload {
            loaded_by_specs: Some(strs(&["task.rb", "task_spec.rb"])),
            ..trace(
                &["boot.rb"],
                &[("task_spec.rb", &["task.rb", "task_spec.rb"])],
                &[],
            )
        }
    }

    fn other(loaded_outside_specs: &[&str]) -> TracePayload {
        TracePayload {
            loaded_outside_specs: Some(strs(loaded_outside_specs)),
            loaded_by_specs: Some(strs(&["other_spec.rb"])),
            ..trace(
                &["boot.rb", "task.rake", "task.rb"],
                &[("other_spec.rb", &["other_spec.rb"])],
                &[],
            )
        }
    }

    #[test]
    fn keeps_a_file_a_spec_loaded_in_one_worker_out_of_the_boot_files() {
        let merged = merge_traces(&[owner(), other(&["task.rake", "task.rb"])]);

        assert_eq!(merged.root, strs(&["boot.rb", "task.rake"]));
    }

    #[test]
    fn keeps_that_file_in_the_dependencies_of_the_spec_that_loaded_it() {
        let merged = merge_traces(&[owner(), other(&["task.rake", "task.rb"])]);

        assert!(merged.specs["task_spec.rb"].contains(&"task.rb".to_string()));
    }

    #[test]
    fn keeps_a_file_a_boot_file_when_code_outside_any_spec_ran_it_in_some_worker() {
        let merged = merge_traces(&[owner(), other(&["task.rake"])]);

        assert_eq!(merged.root, strs(&["boot.rb", "task.rake", "task.rb"]));
    }

    #[test]
    fn keeps_a_file_a_boot_file_when_a_trace_does_not_say_how_it_was_loaded() {
        let silent = trace(&["boot.rb", "task.rb"], &[], &[]);

        assert_eq!(
            merge_traces(&[owner(), silent]).root,
            strs(&["boot.rb", "task.rb"])
        );
    }

    #[test]
    fn keeps_a_file_a_boot_file_when_no_spec_file_loaded_it_anywhere() {
        let merged = merge_traces(&[
            other(&["task.rake", "task.rb"]),
            other(&["task.rake", "task.rb"]),
        ]);

        assert_eq!(merged.root, strs(&["boot.rb", "task.rake", "task.rb"]));
    }

    fn previous_map() -> TestMap {
        TestMap {
            version: MAP_VERSION,
            created_at: String::new(),
            ruby_version: Some("4.0.10".to_string()),
            inventory: [("a.rb".to_string(), "1".to_string())].into(),
            root: strs(&["boot.rb"]),
            specs: lists(&[("s1", &["a.rb"]), ("s2", &["b.rb"]), ("gone", &["c.rb"])]),
            indirect_dependencies: FileLists::new(),
            failed: strs(&["s2"]),
            registries: Registries::new(),
            history: vec![],
        }
    }

    fn update(
        previous: Option<TestMap>,
        trace: TracePayload,
        full_run: bool,
        ran: &[&str],
        failed: &[&str],
    ) -> TestMap {
        update_map(UpdateInput {
            previous,
            trace,
            inventory: Inventory::new(),
            full_run,
            ran: strs(ran),
            failed: strs(failed),
            existing_specs: strs(&["s1", "s2"]),
            registries: Registries::new(),
            command: HistoryCommand::Run,
            commit: None,
        })
    }

    fn partial_update() -> TestMap {
        update(
            Some(previous_map()),
            trace(&["other.rb"], &[("s1", &["a2.rb"])], &[]),
            false,
            &["s1"],
            &[],
        )
    }

    #[test]
    fn adds_what_a_spec_used_to_what_it_used_before_keeps_others_and_drops_deleted_specs() {
        assert_eq!(
            partial_update().specs,
            lists(&[("s1", &["a.rb", "a2.rb"]), ("s2", &["b.rb"])])
        );
    }

    #[test]
    fn keeps_the_old_root_on_a_partial_run() {
        assert_eq!(partial_update().root, strs(&["boot.rb"]));
    }

    #[test]
    fn keeps_a_failure_for_a_spec_that_did_not_run() {
        assert_eq!(partial_update().failed, strs(&["s2"]));
    }

    fn full_update() -> TestMap {
        update(
            Some(previous_map()),
            trace(&["new_boot.rb"], &[("s1", &[]), ("s2", &[])], &[]),
            true,
            &["s1", "s2"],
            &[],
        )
    }

    #[test]
    fn clears_a_failure_once_the_spec_passes() {
        assert!(full_update().failed.is_empty());
    }

    #[test]
    fn replaces_the_root_on_a_full_run() {
        assert_eq!(full_update().root, strs(&["new_boot.rb"]));
    }

    fn update_with_history(
        from: Option<TestMap>,
        command: HistoryCommand,
        ran: &[&str],
        failed: &[&str],
    ) -> TestMap {
        update_map(UpdateInput {
            previous: from,
            trace: empty_trace(),
            inventory: Inventory::new(),
            full_run: command == HistoryCommand::Record,
            ran: strs(ran),
            failed: strs(failed),
            existing_specs: strs(&["s1", "s2"]),
            registries: Registries::new(),
            command,
            commit: Some("abc123".to_string()),
        })
    }

    #[test]
    fn appends_one_history_entry_per_saved_run_newest_last() {
        let recorded = update_with_history(
            Some(previous_map()),
            HistoryCommand::Record,
            &["s1", "s2", "gone"],
            &["s2", "gone"],
        );
        let ran = update_with_history(Some(recorded.clone()), HistoryCommand::Run, &["s1"], &[]);

        assert_eq!(
            ran.history,
            vec![
                HistoryEntry {
                    at: recorded.created_at.clone(),
                    command: HistoryCommand::Record,
                    commit: Some("abc123".to_string()),
                    full: true,
                    ran: 3,
                    failed: 1,
                },
                HistoryEntry {
                    at: ran.created_at.clone(),
                    command: HistoryCommand::Run,
                    commit: Some("abc123".to_string()),
                    full: false,
                    ran: 1,
                    failed: 0,
                },
            ]
        );
    }

    #[test]
    fn starts_the_history_on_the_first_save() {
        let first = update_with_history(None, HistoryCommand::Record, &["s1"], &[]);

        assert_eq!(first.history.len(), 1);
    }

    fn after_many_runs() -> TestMap {
        (0..HISTORY_LIMIT + 5).fold(previous_map(), |map, _| {
            update_with_history(Some(map), HistoryCommand::Run, &["s1"], &[])
        })
    }

    #[test]
    fn keeps_only_the_newest_history_entries() {
        assert_eq!(after_many_runs().history.len(), HISTORY_LIMIT);
    }

    #[test]
    fn puts_the_newest_entry_last() {
        let map = after_many_runs();

        assert_eq!(map.history.last().unwrap().at, map.created_at);
    }

    #[test]
    fn stamps_the_map_like_a_javascript_iso_date() {
        let map = update_with_history(None, HistoryCommand::Record, &["s1"], &[]);

        assert!(
            regex::Regex::new(r"^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d\.\d{3}Z$")
                .unwrap()
                .is_match(&map.created_at)
        );
    }

    fn with_spec_targets() -> TestMap {
        let previous = TestMap {
            specs: lists(&[
                ("a_spec.rb", &["reporter.rb"]),
                ("b_spec.rb", &["reporter.rb"]),
            ]),
            indirect_dependencies: lists(&[
                ("reporter.rb", &["a_spec.rb", "config.yml"]),
                ("old.rb", &["b_spec.rb"]),
            ]),
            root: vec![],
            failed: vec![],
            inventory: Inventory::new(),
            ..previous_map()
        };
        update_map(UpdateInput {
            previous: Some(previous),
            trace: trace(
                &[],
                &[
                    ("a_spec.rb", &["reporter.rb"]),
                    ("b_spec.rb", &["reporter.rb"]),
                ],
                &[
                    ("reporter.rb", &["b_spec.rb", "concern.rb"]),
                    ("new.rb", &["a_spec.rb"]),
                ],
            ),
            inventory: Inventory::new(),
            full_run: true,
            ran: strs(&["a_spec.rb", "b_spec.rb"]),
            failed: vec![],
            existing_specs: strs(&["a_spec.rb", "b_spec.rb"]),
            registries: Registries::new(),
            command: HistoryCommand::Record,
            commit: None,
        })
    }

    #[test]
    fn drops_indirect_dependencies_on_spec_files_and_keeps_the_other_targets() {
        assert_eq!(
            with_spec_targets().indirect_dependencies,
            lists(&[("reporter.rb", &["concern.rb", "config.yml"])])
        );
    }

    #[test]
    fn does_not_reach_one_spec_from_another_through_a_shared_source() {
        let map = with_spec_targets();

        assert_eq!(
            dependencies_of("b_spec.rb", &map)
                .into_iter()
                .collect::<Vec<_>>(),
            strs(&["concern.rb", "config.yml", "reporter.rb"])
        );
    }

    #[test]
    fn lists_every_file_a_trace_mentions_once() {
        let mut files = files_in_trace(&trace(
            &["boot.rb"],
            &[("s1", &["x.rb", "boot.rb"])],
            &[("x.rb", &["d.yml"])],
        ));
        files.sort();

        assert_eq!(files, strs(&["boot.rb", "d.yml", "x.rb"]));
    }

    #[test]
    fn lists_every_file_a_map_mentions_once() {
        let map = TestMap {
            root: strs(&["boot.rb"]),
            specs: lists(&[("s1", &["x.rb", "boot.rb"])]),
            indirect_dependencies: lists(&[("x.rb", &["d.yml"])]),
            ..previous_map()
        };
        let mut files = files_in_map(&map);
        files.sort();

        assert_eq!(files, strs(&["boot.rb", "d.yml", "x.rb"]));
    }

    fn spec_trace() -> TracePayload {
        trace(&[], &[("a_spec.rb", &[]), ("b_spec.rb", &["x.rb"])], &[])
    }

    #[test]
    fn lists_the_specs_the_trace_has_no_entry_for_even_when_an_entry_is_empty() {
        assert_eq!(
            specs_without_trace(
                &spec_trace(),
                &strs(&["a_spec.rb", "b_spec.rb", "c_spec.rb"])
            ),
            strs(&["c_spec.rb"])
        );
    }

    #[test]
    fn lists_every_spec_when_the_trace_has_none() {
        let boot_only = trace(&["boot.rb"], &[], &[]);

        assert_eq!(
            specs_without_trace(&boot_only, &strs(&["a_spec.rb"])),
            strs(&["a_spec.rb"])
        );
    }
}
