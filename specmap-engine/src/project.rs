use crate::diagnostics::{
    config_lines, inventory_lines, map_lines, root_line, ruby_line, save_lines as debug_save_lines,
    selection_lines,
};
use crate::git::head_commit;
use crate::inventory::{add_missing, build_inventory_with_stats};
use crate::log::{Logger, Topic, seconds};
use crate::map_age::age_in_hours;
use crate::map_store::{SavePlan, map_path, plan_save, read_map, save_map, traces_path};
use crate::registry_files::{registry_hits, snapshot_registries};
use crate::reports::save_lines;
use crate::root::git_project;
use crate::route_files::route_hit;
use crate::rspec::{
    RspecOutput, RunOptions, RunResult, assert_specs_found, command_line, discover_specs,
    run_traced, traced_command,
};
use crate::ruby::{RUBY_PROBE_LIMIT, probe_ruby_version};
use anyhow::Result;
use chrono::Utc;
use specmap_config::{CONFIG_FILE, Config, load_config};
use specmap_core::ruby_version::assert_supported_ruby;
use specmap_core::selection::{SelectInput, changed_files_of, full_run_checks, select_specs};
use specmap_core::test_map::{UpdateInput, files_in_map, files_in_trace, update_map};
use specmap_core::types::{
    HistoryCommand, Inventory, MapDetails, Selection, TestMap, TracePayload,
};
use std::path::PathBuf;
use std::time::Instant;

pub struct ProjectState {
    pub root: PathBuf,
    pub config: Config,
    pub test_map: Option<TestMap>,
    pub inventory: Inventory,
    pub all_specs: Vec<String>,
    pub selection: Selection,
    pub ruby_version: Option<String>,
}

pub fn inspect_project(root_flag: &str, log: &dyn Logger) -> Result<ProjectState> {
    let root = git_project(root_flag)?;
    log.debug(Topic::Root, &root_line(root_flag, &root.to_string_lossy()));
    let config_file = root.join(CONFIG_FILE);
    let config = load_config(&root)?;
    log.attach(&root);
    let config_path = config_file.to_string_lossy().into_owned();
    let has_config = config_file.exists();
    log.info(
        Some(Topic::Config),
        &if has_config {
            format!("Loaded {config_path}")
        } else {
            format!("No {CONFIG_FILE}: using the defaults")
        },
    );
    for line in config_lines(&config, has_config.then_some(config_path.as_str())) {
        log.debug(Topic::Config, &line);
    }
    let read = read_map(&root);
    for line in map_lines(&read, &map_path(&root).to_string_lossy()) {
        log.debug(Topic::Map, &line);
    }
    let test_map = read.test_map.clone();
    let map_age_hours = test_map
        .as_ref()
        .and_then(|map| age_in_hours(&map.created_at, Utc::now()));
    match &test_map {
        Some(map) => log.info(
            Some(Topic::Map),
            &format!(
                "Loaded map version {}: {} specs, {} boot files, {} failing, recorded {}",
                map.version,
                map.specs.len(),
                map.root.len(),
                map.failed.len(),
                map_age_hours.map_or("at an unknown time".to_string(), |age| format!(
                    "{age}h ago"
                ))
            ),
        ),
        None => log.warn(
            Some(Topic::Map),
            &format!(
                "No map: {}",
                read.reason.as_deref().unwrap_or("unknown reason")
            ),
        ),
    }
    let tracked = test_map.as_ref().map(files_in_map).unwrap_or_default();
    let (inventory, stats) = build_inventory_with_stats(&root, &config, &tracked)?;
    let all_specs = discover_specs(&root, &config)?;
    let ruby_version = match probe_ruby_version(&root, &config.env, RUBY_PROBE_LIMIT) {
        Ok(version) => Some(version),
        Err(reason) => {
            log.warn(Some(Topic::Ruby), &reason);
            None
        }
    };
    assert_specs_found(&all_specs, &config.test_globs, &root)?;
    let changed_files = test_map
        .as_ref()
        .map(|map| changed_files_of(map, &inventory, &config))
        .unwrap_or_default();
    for line in inventory_lines(&stats, &changed_files) {
        log.debug(Topic::Inventory, &line);
    }
    log.debug(
        Topic::Ruby,
        &ruby_line(
            ruby_version.as_deref(),
            test_map.as_ref().map(|map| map.ruby_version.as_deref()),
        ),
    );
    let registries = registry_hits(&root, &config, test_map.as_ref(), &inventory);
    let routes = route_hit(&root, &config, test_map.as_ref(), &inventory);
    let input = SelectInput {
        test_map: test_map.as_ref(),
        inventory: &inventory,
        all_specs: &all_specs,
        config: &config,
        ruby_version: ruby_version.as_deref(),
        registries: &registries,
        routes: routes.as_ref(),
        map_age_hours,
    };
    let selection = select_specs(&input);
    for line in selection_lines(&full_run_checks(&input), &selection) {
        log.debug(Topic::Selection, &line);
    }
    if selection.full {
        log.warn(
            Some(Topic::Selection),
            &format!(
                "Full run: {}",
                selection.full_reason.as_deref().unwrap_or_default()
            ),
        );
    }
    log.info(
        Some(Topic::Selection),
        &format!(
            "{} of {} specs selected",
            selection.selected.len(),
            all_specs.len()
        ),
    );
    Ok(ProjectState {
        root,
        config,
        test_map,
        inventory,
        all_specs,
        selection,
        ruby_version,
    })
}

pub fn map_details(state: &ProjectState, trace: &TracePayload) -> MapDetails {
    MapDetails {
        tool_version: env!("CARGO_PKG_VERSION").to_string(),
        ruby_version: trace.ruby_version.clone(),
        commit: head_commit(&state.root),
    }
}

pub struct DryRunPlan {
    pub command: Vec<String>,
    pub save: SavePlan,
    pub save_lines: Vec<String>,
}

pub fn plan_traced_run(
    state: &ProjectState,
    specs: &[String],
    log: &dyn Logger,
) -> Result<DryRunPlan> {
    assert_supported_ruby(state.ruby_version.as_deref())?;
    let command = traced_command(&state.config, specs);
    let save = plan_save(&state.root)?;
    log.debug(
        Topic::Rspec,
        &format!("would run: {}", command_line(&command)),
    );
    let lines = save_lines(&save);
    for line in &lines {
        log.debug(Topic::Save, line);
    }
    Ok(DryRunPlan {
        command,
        save,
        save_lines: lines,
    })
}

pub struct TracedOutcome {
    pub next: TestMap,
    pub result: RunResult,
}

fn topic_of(name: &str) -> Topic {
    match name {
        "traces" => Topic::Traces,
        _ => Topic::Rspec,
    }
}

pub fn run_and_save(
    state: &ProjectState,
    ran: &[String],
    full_run: bool,
    command: HistoryCommand,
    stdio: RspecOutput,
    log: &dyn Logger,
) -> Result<TracedOutcome> {
    let debug = |topic: &str, message: &str| log.debug(topic_of(topic), message);
    let info = |topic: &str, message: &str| log.info(Some(topic_of(topic)), message);
    let result = run_traced(
        &state.root,
        &state.config,
        ran,
        RunOptions {
            stdio,
            keep_traces_in: Some(traces_path(&state.root)),
            debug: &debug,
            info: &info,
        },
    )?;
    let inventory = add_missing(
        &state.root,
        &state.config,
        state.inventory.clone(),
        &files_in_trace(&result.trace),
    )?;
    let details = map_details(state, &result.trace);
    let next = update_map(UpdateInput {
        previous: state.test_map.clone(),
        trace: result.trace.clone(),
        registries: snapshot_registries(&state.root, &state.config, &inventory),
        inventory,
        full_run,
        ran: ran.to_vec(),
        failed: result.failed_specs.clone(),
        existing_specs: state.all_specs.clone(),
        command,
        commit: details.commit.clone(),
    });
    let plan = plan_save(&state.root)?;
    let saving = Instant::now();
    save_map(&state.root, &next, &details)?;
    if let Some(entry) = next.history.last() {
        for line in debug_save_lines(&plan, entry, &seconds(saving.elapsed())) {
            log.debug(Topic::Save, &line);
        }
    }
    log.info(
        Some(Topic::Save),
        &format!(
            "Saved the map: {} specs, {} boot files, {} failing",
            next.specs.len(),
            next.root.len(),
            next.failed.len()
        ),
    );
    if !plan.removes.is_empty() {
        log.warn(
            Some(Topic::Save),
            &format!(
                "Deleted leftovers from older versions: {}",
                plan.removes.join(", ")
            ),
        );
    }
    Ok(TracedOutcome { next, result })
}
