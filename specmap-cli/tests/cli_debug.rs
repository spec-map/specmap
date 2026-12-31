mod support_e1;

use specmap_test_utilities::{Sandbox, SandboxOptions, specmap};
use std::collections::BTreeSet;
use std::fs;
use support_e1::{
    CUSTOM_CONFIG, Format, RootMode, SECRET_DEBUG, SHELF_ITEM, STATE, StateSnapshot, debug_lines,
    expect_same_result, map_files, no_env, sorted_entries, temp_dir, topics, trace_count,
    with_secret_env, write_config,
};

fn set(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| name.to_string()).collect()
}

fn init_debug(mode: RootMode, format: Format, dry_run: bool) {
    let root = temp_dir("specmap-init-debug-");
    let mut args = vec!["init"];
    args.extend(&format.flags);
    if dry_run {
        args.push("--dry-run");
    }
    let plain = mode.run(&args, root.path(), &no_env());
    let written = sorted_entries(root.path());
    let _ = fs::remove_file(root.path().join(".specmap/specmap.yml"));
    let mut debug_args = args.clone();
    debug_args.push("--debug");
    let debug = mode.run(&debug_args, root.path(), &no_env());
    expect_same_result(&plain, &debug);
    assert_eq!(sorted_entries(root.path()), written);
    assert_eq!(topics(&debug.stderr), set(&["root", "init"]));
}

fn init_debug_real(mode: RootMode, format: Format) {
    init_debug(mode, format, false)
}

fn init_debug_dry(mode: RootMode, format: Format) {
    init_debug(mode, format, true)
}

matrix!(init_debug_without_dry_run, init_debug_real);
matrix!(init_debug_with_dry_run, init_debug_dry);

#[test]
fn init_debug_keeps_the_lines_logged_before_a_failure_ahead_of_the_error() {
    let root = temp_dir("specmap-init-debug-");
    write_config(root.path(), "test_runner: rspec\n");
    let debug = specmap(&["init", "--debug"], root.path(), &no_env());
    let lines: Vec<&str> = debug.stderr.lines().collect();
    let last_debug = lines
        .iter()
        .rposition(|line| line.starts_with("debug "))
        .unwrap();
    assert_eq!(debug.exit_code, 2);
    assert!(
        lines[..=last_debug]
            .iter()
            .all(|line| line.starts_with("debug "))
    );
    assert!(
        lines[last_debug + 1..]
            .join("\n")
            .contains("exists (use --force)")
    );
}

#[test]
fn init_debug_with_the_custom_config_names_the_existing_file() {
    let root = temp_dir("specmap-init-debug-");
    write_config(root.path(), CUSTOM_CONFIG);
    let debug = specmap(&["init", "--debug", "--force"], root.path(), &no_env());
    assert!(
        debug_lines(&debug.stderr)
            .iter()
            .any(|line| line.contains("already there"))
    );
}

fn no_map_reason(arrange: impl FnOnce(&Sandbox), reason: &str) {
    let sandbox = Sandbox::create(SandboxOptions::default());
    arrange(&sandbox);
    let root = sandbox.root.to_string_lossy().into_owned();
    let result = specmap(
        &["run", "--dry-run", "--debug", "--root", &root],
        &std::env::temp_dir(),
        &no_env(),
    );
    let expected = format!(": {reason}");
    assert_eq!(result.exit_code, 0);
    assert!(
        debug_lines(&result.stderr)
            .iter()
            .any(|line| { line.contains(" map: no map at ") && line.ends_with(&expected) })
    );
    assert!(result.stdout.contains("(no map recorded)"));
}

fn edit_meta(sandbox: &Sandbox, edit: impl FnOnce(&mut serde_json::Value)) {
    let path = format!("{STATE}/map/meta.json");
    let mut meta: serde_json::Value = serde_json::from_str(&sandbox.read(&path)).unwrap();
    edit(&mut meta);
    sandbox.write(&path, &meta.to_string());
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn the_map_topic_names_a_missing_meta_file() {
    no_map_reason(
        |sandbox| sandbox.remove(&format!("{STATE}/map/meta.json")),
        "meta.json is missing",
    );
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn the_map_topic_names_a_wrong_version() {
    no_map_reason(
        |sandbox| edit_meta(sandbox, |meta| meta["version"] = 6.into()),
        "meta.json version 6, expected 8",
    );
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn the_map_topic_names_a_history_that_is_not_a_list() {
    no_map_reason(
        |sandbox| edit_meta(sandbox, |meta| meta["history"] = serde_json::json!({})),
        "meta.json history is not a list",
    );
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn the_map_topic_names_a_missing_data_file() {
    no_map_reason(
        |sandbox| sandbox.remove(&format!("{STATE}/map/indirect-dependencies.json")),
        "indirect-dependencies.json is missing",
    );
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn the_map_topic_names_a_data_file_that_is_not_json() {
    no_map_reason(
        |sandbox| sandbox.write(&format!("{STATE}/map/indirect-dependencies.json"), "{"),
        "indirect-dependencies.json is not valid JSON",
    );
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn the_map_topic_names_a_count_mismatch() {
    no_map_reason(
        |sandbox| sandbox.write(&format!("{STATE}/map/failed.json"), "[\"spec/x_spec.rb\"]"),
        "failed.json has 1 entries, meta.json counts 0",
    );
}

fn traced_debug(command: &'static str, mode: RootMode, format: Format, dry_run: bool) {
    let sandbox = Sandbox::create(SandboxOptions::default());
    let config = sandbox.read(".specmap/specmap.yml");
    sandbox.write(
        ".specmap/specmap.yml",
        &with_secret_env(&config, "SEL_DEBUG_SECRET", SECRET_DEBUG),
    );
    sandbox.record();
    let snapshot = StateSnapshot::take(&sandbox);
    let original = sandbox.read(SHELF_ITEM);
    sandbox.write(SHELF_ITEM, &format!("{original}\n# change\n"));
    let mut args = vec![command];
    args.extend(&format.flags);
    if dry_run {
        args.push("--dry-run");
    }
    let plain = mode.run(&args, &sandbox.root, &no_env());
    let plain_map = (!dry_run).then(|| map_files(&sandbox));
    let plain_traces = (!dry_run).then(|| trace_count(&sandbox));
    snapshot.restore();
    let mut debug_args = args.clone();
    debug_args.push("--debug");
    let debug = mode.run(&debug_args, &sandbox.root, &no_env());
    if !dry_run {
        assert_eq!(Some(map_files(&sandbox)), plain_map);
        assert_eq!(Some(trace_count(&sandbox)), plain_traces);
    }
    expect_same_result(&plain, &debug);
    let expected = if dry_run {
        set(&[
            "root",
            "config",
            "map",
            "inventory",
            "ruby",
            "selection",
            "rspec",
            "save",
        ])
    } else {
        set(&[
            "root",
            "config",
            "map",
            "inventory",
            "ruby",
            "selection",
            "rspec",
            "traces",
            "save",
        ])
    };
    assert_eq!(topics(&debug.stderr), expected);
    if dry_run {
        assert!(
            debug_lines(&debug.stderr)
                .iter()
                .any(|line| { line.contains(" rspec: would ") || line.contains(" save: would ") })
        );
    }
}

fn map_debug(mode: RootMode, format: Format) {
    traced_debug("map", mode, format, false)
}

fn map_debug_dry(mode: RootMode, format: Format) {
    traced_debug("map", mode, format, true)
}

fn run_debug(mode: RootMode, format: Format) {
    traced_debug("run", mode, format, false)
}

fn run_debug_dry(mode: RootMode, format: Format) {
    traced_debug("run", mode, format, true)
}

matrix!(
    #[ignore = "needs Docker, Ruby and Postgres"]
    map_debug_gives_the_same_result,
    map_debug
);
matrix!(
    #[ignore = "needs Docker, Ruby and Postgres"]
    map_debug_dry_run_gives_the_same_result,
    map_debug_dry
);
matrix!(
    #[ignore = "needs Docker, Ruby and Postgres"]
    run_debug_gives_the_same_result,
    run_debug
);
matrix!(
    #[ignore = "needs Docker, Ruby and Postgres"]
    run_debug_dry_run_gives_the_same_result,
    run_debug_dry
);
