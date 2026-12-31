use specmap_config::{CONFIG_FILE, Config, STATE_DIR};
use specmap_core::selection::FullRunCheck;
use specmap_core::types::{HistoryEntry, Selection, TracePayload};
use std::collections::BTreeMap;

use crate::inventory::InventoryStats;
use crate::map_store::{MapRead, SavePlan};

fn json_list(values: &[String]) -> String {
    serde_json::to_string(values).unwrap()
}

fn json_text(value: &str) -> String {
    serde_json::to_string(value).unwrap()
}

pub fn root_line(flag: &str, resolved: &str) -> String {
    format!("--root {flag} resolved to {resolved}")
}

pub fn config_lines(config: &Config, file: Option<&str>) -> Vec<String> {
    let first = match file {
        None => format!("no {CONFIG_FILE}: using the defaults"),
        Some(path) => format!("read {path}"),
    };
    let env_names = if config.env.is_empty() {
        "(none)".to_string()
    } else {
        config.env.keys().cloned().collect::<Vec<_>>().join(", ")
    };
    vec![
        first,
        format!("test_runner: {}", json_text(&config.test_runner)),
        format!("test_globs: {}", json_list(&config.test_globs)),
        format!("test_command: {}", json_list(&config.test_command)),
        format!(
            "mandatory_test_globs: {}",
            json_list(&config.mandatory_test_globs)
        ),
        format!("full_run_globs: {}", json_list(&config.full_run_globs)),
        format!("ignore_globs: {}", json_list(&config.ignore_globs)),
        format!(
            "constant_registries: {}",
            json_list(&config.constant_registries)
        ),
        format!("route_files: {}", json_list(&config.route_files)),
        format!(
            "dependents_only_globs: {}",
            json_list(&config.dependents_only_globs)
        ),
        format!("env: {env_names} (names only)"),
    ]
}

pub fn map_lines(read: &MapRead, path: &str) -> Vec<String> {
    match &read.test_map {
        None => {
            let reason = read.reason.as_deref().unwrap_or("unknown reason");
            vec![format!("no map at {path}: {reason}")]
        }
        Some(test_map) => vec![format!(
            "loaded map version {} from {}: {} specs, {} boot files, {} indirect dependencies, {} failing, {} runs in its history",
            test_map.version,
            path,
            test_map.specs.len(),
            test_map.root.len(),
            test_map.indirect_dependencies.len(),
            test_map.failed.len(),
            test_map.history.len()
        )],
    }
}

pub fn inventory_lines(stats: &InventoryStats, changed_files: &[String]) -> Vec<String> {
    let changed = if changed_files.is_empty() {
        String::new()
    } else {
        format!(": {}", changed_files.join(", "))
    };
    vec![
        format!(
            "git listed {} files; ignore_globs removed {}, {}/ {}; the traces added {}; {} hashed",
            stats.listed, stats.ignored, STATE_DIR, stats.state, stats.traced, stats.hashed
        ),
        format!("{} changed files{}", changed_files.len(), changed),
    ]
}

pub fn ruby_line(current: Option<&str>, test_map_ruby: Option<Option<&str>>) -> String {
    let traced = match test_map_ruby {
        None => "(no map)",
        Some(version) => version.unwrap_or("unknown"),
    };
    format!(
        "Ruby in use: {}; the map was traced with {}",
        current.unwrap_or("unknown"),
        traced
    )
}

pub fn selection_lines(checks: &[FullRunCheck], selection: &Selection) -> Vec<String> {
    let mut lines: Vec<String> = checks
        .iter()
        .map(|check| {
            format!(
                "full-run check \"{}\": {}",
                check.check,
                check.fired.as_deref().unwrap_or("did not fire")
            )
        })
        .collect();
    if selection.full {
        lines.push(format!(
            "full run: {}",
            selection.full_reason.as_deref().unwrap_or("")
        ));
        return lines;
    }
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for reason in selection.selected.values().flatten() {
        *counts.entry(reason.kind()).or_insert(0) += 1;
    }
    let by_kind = counts
        .iter()
        .map(|(kind, count)| format!("{kind} {count}"))
        .collect::<Vec<_>>()
        .join(", ");
    let reasons = if by_kind.is_empty() {
        String::new()
    } else {
        format!("; reasons: {by_kind}")
    };
    lines.push(format!(
        "{} specs selected, {} skipped{}",
        selection.selected.len(),
        selection.skipped.len(),
        reasons
    ));
    lines
}

pub fn rspec_start_lines(command: &str, added: &[(String, String)]) -> Vec<String> {
    let mut lines = vec![format!("command: {command}")];
    lines.extend(
        added
            .iter()
            .map(|(name, value)| format!("env {name}={value}")),
    );
    lines
}

pub fn rspec_end_line(exit_code: i32, duration: &str) -> String {
    format!("exited with {exit_code} in {duration}")
}

pub fn trace_file_line(name: &str, bytes: usize) -> String {
    format!("read {name} ({bytes} bytes)")
}

pub fn merged_trace_line(trace: &TracePayload) -> String {
    format!(
        "merged: {} specs, {} boot files, {} indirect dependencies, {} failing, Ruby {}",
        trace.specs.len(),
        trace.root.len(),
        trace.indirect_dependencies.len(),
        trace.failed.as_ref().map_or(0, Vec::len),
        trace.ruby_version.as_deref().unwrap_or("unknown")
    )
}

pub fn save_lines(plan: &SavePlan, entry: &HistoryEntry, duration: &str) -> Vec<String> {
    let mut lines: Vec<String> = plan
        .writes
        .iter()
        .map(|write| {
            let verb = if write.exists { "replaced" } else { "created" };
            format!("{verb} {}", write.path)
        })
        .collect();
    lines.extend(plan.removes.iter().map(|path| format!("deleted {path}")));
    lines.push(format!(
        "history entry: {}",
        serde_json::to_string(entry).unwrap()
    ));
    lines.push(format!("saved in {duration}"));
    lines
}

pub fn init_line(path: &str, existing: bool, force: bool) -> String {
    format!(
        "{}: {}, --force {}",
        path,
        if existing {
            "already there"
        } else {
            "not there yet"
        },
        if force { "on" } else { "off" }
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map_store::PlannedWrite;
    use specmap_core::types::{HistoryCommand, SelectionReason};

    fn strings(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    fn config_with_secret() -> Config {
        Config {
            env: BTreeMap::from([("API_TOKEN".to_string(), "s3cr3t".to_string())]),
            ..Config::default()
        }
    }

    fn checks() -> Vec<FullRunCheck> {
        vec![
            FullRunCheck {
                check: "no map",
                fired: None,
            },
            FullRunCheck {
                check: "Ruby",
                fired: None,
            },
            FullRunCheck {
                check: "full-run file",
                fired: Some("full-run file changed: Gemfile".to_string()),
            },
            FullRunCheck {
                check: "boot file",
                fired: None,
            },
        ]
    }

    #[test]
    fn config_lines_start_with_the_file_read() {
        let lines = config_lines(&config_with_secret(), Some("/p/specmap.yml"));

        assert_eq!(lines[0], "read /p/specmap.yml");
    }

    #[test]
    fn config_lines_log_the_env_names_never_their_values() {
        let lines = config_lines(&config_with_secret(), Some("/p/specmap.yml"));

        assert!(lines.contains(&"env: API_TOKEN (names only)".to_string()));
        assert!(!lines.join("\n").contains("s3cr3t"));
    }

    #[test]
    fn config_lines_without_a_file_say_the_defaults_are_used() {
        let lines = config_lines(&Config::default(), None);

        assert_eq!(lines[0], "no .specmap/specmap.yml: using the defaults");
    }

    #[test]
    fn config_lines_format_lists_like_json() {
        let lines = config_lines(&Config::default(), None);

        assert_eq!(lines[2], "test_globs: [\"spec/**/*_spec.rb\"]");
    }

    #[test]
    fn config_lines_without_env_say_none() {
        let lines = config_lines(&Config::default(), None);

        assert_eq!(lines.last().unwrap(), "env: (none) (names only)");
    }

    #[test]
    fn map_lines_name_why_there_is_no_map() {
        let read = MapRead {
            test_map: None,
            reason: Some("meta.json is missing".to_string()),
        };

        assert_eq!(
            map_lines(&read, "/p/.specmap/map"),
            strings(&["no map at /p/.specmap/map: meta.json is missing"])
        );
    }

    #[test]
    fn selection_lines_list_each_check_then_the_fired_full_run() {
        let selection = Selection {
            full: true,
            full_reason: Some("full-run file changed: Gemfile".to_string()),
            selected: BTreeMap::new(),
            skipped: vec![],
            changed_files: strings(&["Gemfile"]),
        };

        let lines = selection_lines(&checks(), &selection);

        assert_eq!(
            lines[lines.len() - 2..],
            strings(&[
                "full-run check \"boot file\": did not fire",
                "full run: full-run file changed: Gemfile",
            ])
        );
    }

    #[test]
    fn selection_lines_count_the_reasons_of_a_partial_selection() {
        let selection = Selection {
            full: false,
            full_reason: None,
            selected: BTreeMap::from([
                ("a_spec.rb".to_string(), vec![SelectionReason::Mandatory]),
                ("b_spec.rb".to_string(), vec![SelectionReason::NewSpec]),
            ]),
            skipped: strings(&["c_spec.rb"]),
            changed_files: vec![],
        };

        let lines = selection_lines(&checks()[..1], &selection);

        assert_eq!(
            lines.last().unwrap(),
            "2 specs selected, 1 skipped; reasons: mandatory 1, new-spec 1"
        );
    }

    #[test]
    fn selection_lines_of_an_empty_selection_have_no_reasons() {
        let selection = Selection {
            full: false,
            full_reason: None,
            selected: BTreeMap::new(),
            skipped: strings(&["c_spec.rb"]),
            changed_files: vec![],
        };

        let lines = selection_lines(&[], &selection);

        assert_eq!(lines, strings(&["0 specs selected, 1 skipped"]));
    }

    #[test]
    fn root_line_shows_the_flag_and_what_it_resolved_to() {
        assert_eq!(root_line(".", "/p"), "--root . resolved to /p");
    }

    #[test]
    fn inventory_lines_list_the_changed_files() {
        let stats = InventoryStats {
            listed: 10,
            ignored: 2,
            state: 1,
            traced: 3,
            hashed: 8,
        };

        assert_eq!(
            inventory_lines(&stats, &strings(&["a.rb", "b.rb"])),
            strings(&[
                "git listed 10 files; ignore_globs removed 2, .specmap/ 1; the traces added 3; 8 hashed",
                "2 changed files: a.rb, b.rb",
            ])
        );
    }

    #[test]
    fn inventory_lines_without_changes_list_none() {
        let lines = inventory_lines(&InventoryStats::default(), &[]);

        assert_eq!(lines[1], "0 changed files");
    }

    #[test]
    fn ruby_line_without_a_map_says_so() {
        assert_eq!(
            ruby_line(Some("4.0.10"), None),
            "Ruby in use: 4.0.10; the map was traced with (no map)"
        );
    }

    #[test]
    fn ruby_line_with_unknown_versions_says_unknown() {
        assert_eq!(
            ruby_line(None, Some(None)),
            "Ruby in use: unknown; the map was traced with unknown"
        );
    }

    #[test]
    fn rspec_lines_show_the_command_and_added_env() {
        let added = vec![("SPECMAP_ROOT".to_string(), "/p".to_string())];

        assert_eq!(
            rspec_start_lines("bundle exec rspec", &added),
            strings(&["command: bundle exec rspec", "env SPECMAP_ROOT=/p"])
        );
    }

    #[test]
    fn rspec_end_line_shows_the_exit_code_and_duration() {
        assert_eq!(rspec_end_line(1, "2.50s"), "exited with 1 in 2.50s");
    }

    #[test]
    fn trace_file_line_shows_the_size() {
        assert_eq!(
            trace_file_line("trace-1.json", 42),
            "read trace-1.json (42 bytes)"
        );
    }

    #[test]
    fn merged_trace_line_counts_the_merged_trace() {
        let trace = TracePayload {
            root: strings(&["boot.rb"]),
            specs: BTreeMap::from([("a_spec.rb".to_string(), vec![])]),
            failed: Some(strings(&["a_spec.rb"])),
            ruby_version: Some("4.0.10".to_string()),
            ..TracePayload::default()
        };

        assert_eq!(
            merged_trace_line(&trace),
            "merged: 1 specs, 1 boot files, 0 indirect dependencies, 1 failing, Ruby 4.0.10"
        );
    }

    #[test]
    fn save_lines_list_writes_deletes_history_and_duration() {
        let plan = SavePlan {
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
            removes: strings(&[".specmap/baseline.json"]),
        };
        let entry = HistoryEntry {
            at: "2026-11-30T00:00:00.000Z".to_string(),
            command: HistoryCommand::Run,
            commit: None,
            full: false,
            ran: 2,
            failed: 0,
        };

        assert_eq!(
            save_lines(&plan, &entry, "0.01s"),
            strings(&[
                "created .specmap/map/",
                "replaced .specmap/traces/",
                "deleted .specmap/baseline.json",
                "history entry: {\"at\":\"2026-11-30T00:00:00.000Z\",\"command\":\"run\",\"commit\":null,\"full\":false,\"ran\":2,\"failed\":0}",
                "saved in 0.01s",
            ])
        );
    }

    #[test]
    fn init_line_shows_whether_the_file_exists_and_force() {
        assert_eq!(
            init_line("/p/specmap.yml", true, false),
            "/p/specmap.yml: already there, --force off"
        );
    }
}
