mod support_e1;

use serde_json::Value;
use specmap_config::DEFAULT_CONFIG_YAML;
use specmap_test_utilities::{Sandbox, SandboxOptions, rspec_marker, specmap, tree_snapshot};
use std::fs;
use support_e1::{
    CUSTOM_CONFIG, Format, LEFTOVERS, MAP_DIR, RootMode, SHELF_ITEM, TRACES_DIR, add_leftovers,
    expect_done_as_planned, json_document, lines_of, no_env, save_lines, shown_command,
    state_entries, string_list, temp_dir, without_mandatory_globs, write_config,
};

fn fr10_init_dry_run(mode: RootMode, format: Format, force: bool, existing: bool) {
    let root = temp_dir("specmap-init-dry-");
    if existing {
        write_config(root.path(), CUSTOM_CONFIG);
    }
    let mut flags = vec!["init"];
    flags.extend(&format.flags);
    if force {
        flags.push("--force");
    }
    let mut dry_command = flags.clone();
    dry_command.push("--dry-run");
    let before = tree_snapshot(root.path());
    let dry = mode.run(&dry_command, root.path(), &no_env());
    assert_eq!(tree_snapshot(root.path()), before);
    let real = mode.run(&flags, root.path(), &no_env());
    let config = root.path().join(".specmap/specmap.yml");
    assert_eq!(dry.exit_code, real.exit_code);
    if existing && !force {
        assert_eq!(dry.exit_code, 2);
        assert_eq!(dry.stdout, real.stdout);
        assert_eq!(dry.stderr, real.stderr);
        assert_eq!(fs::read_to_string(&config).unwrap(), CUSTOM_CONFIG);
        return;
    }
    assert_eq!(fs::read_to_string(&config).unwrap(), DEFAULT_CONFIG_YAML);
    if format.json {
        let planned = json_document(&dry.stdout);
        let mut done = json_document(&real.stdout);
        done["dryRun"] = Value::Bool(true);
        assert_eq!(planned, done);
        assert_eq!(planned["overwritten"], existing);
    } else {
        let written = real.stdout.trim_end().strip_prefix("wrote ").unwrap();
        let replacing = if existing {
            " (replacing the existing file)"
        } else {
            ""
        };
        assert_eq!(dry.stdout, format!("would write {written}{replacing}\n"));
    }
}

matrix!(fr10_init_dry_run_fresh, fr10_init_dry_run, false, false);
matrix!(
    fr10_init_dry_run_fresh_forced,
    fr10_init_dry_run,
    true,
    false
);
matrix!(
    fr10_init_dry_run_existing_refused,
    fr10_init_dry_run,
    false,
    true
);
matrix!(
    fr10_init_dry_run_existing_forced,
    fr10_init_dry_run,
    true,
    true
);

fn plan_dry_run(mode: RootMode, format: Format, changed: bool) {
    let sandbox = Sandbox::create(SandboxOptions::default());
    if changed {
        let original = sandbox.read(SHELF_ITEM);
        sandbox.write(SHELF_ITEM, &format!("{original}\n# change\n"));
    }
    let before = tree_snapshot(&sandbox.root);
    let mut dry_command = vec!["plan"];
    dry_command.extend(&format.flags);
    let real_command = dry_command.clone();
    dry_command.push("--dry-run");
    let dry = mode.run(&dry_command, &sandbox.root, &no_env());
    assert_eq!(tree_snapshot(&sandbox.root), before);
    let real = mode.run(&real_command, &sandbox.root, &no_env());
    assert_eq!(dry.exit_code, 0);
    if format.json {
        let mut expected = json_document(&real.stdout);
        expected["dryRun"] = Value::Bool(true);
        assert_eq!(json_document(&dry.stdout), expected);
    } else {
        assert_eq!(dry.stdout, real.stdout);
    }
}

fn fr10_plan_dry_run_nothing_changed(mode: RootMode, format: Format) {
    plan_dry_run(mode, format, false)
}

fn fr10_plan_dry_run_a_model_changed(mode: RootMode, format: Format) {
    plan_dry_run(mode, format, true)
}

matrix!(
    #[ignore = "needs Docker, Ruby and Postgres"]
    fr10_plan_dry_run_nothing_changed_matrix,
    fr10_plan_dry_run_nothing_changed
);
matrix!(
    #[ignore = "needs Docker, Ruby and Postgres"]
    fr10_plan_dry_run_a_model_changed_matrix,
    fr10_plan_dry_run_a_model_changed
);

fn plan_document(
    sandbox: &Sandbox,
    command: &str,
    env: &std::collections::BTreeMap<String, String>,
) -> Value {
    let root = sandbox.root.to_string_lossy().into_owned();
    let result = specmap(
        &[command, "--json", "--dry-run", "--root", root.as_str()],
        &sandbox.root,
        env,
    );
    json_document(&result.stdout)
}

fn fr10_map_dry_run(mode: RootMode, format: Format, leftovers: bool) {
    let sandbox = Sandbox::create(SandboxOptions::default());
    let marker = rspec_marker();
    let total = sandbox.selection()["total"].as_u64().unwrap();
    if leftovers {
        sandbox.remove(".specmap/map");
        add_leftovers(&sandbox);
    }
    let before = tree_snapshot(&sandbox.root);
    let mut command = vec!["map"];
    command.extend(&format.flags);
    let mut dry_command = command.clone();
    dry_command.push("--dry-run");
    let dry = mode.run(&dry_command, &sandbox.root, &marker.env);
    let plan = plan_document(&sandbox, "map", &marker.env);
    assert_eq!(dry.exit_code, 0);
    assert_eq!(marker.started(), None);
    assert_eq!(tree_snapshot(&sandbox.root), before);
    assert_eq!(plan["specFiles"].as_u64().unwrap(), total);
    assert!(string_list(&plan["command"]).contains(&"--require".to_string()));
    assert_eq!(string_list(&plan["writes"]), vec![MAP_DIR, TRACES_DIR]);
    let mut removes = string_list(&plan["removes"]);
    removes.sort();
    let mut expected: Vec<String> = if leftovers {
        LEFTOVERS.iter().map(|path| path.to_string()).collect()
    } else {
        vec![]
    };
    expected.sort();
    assert_eq!(removes, expected);
    if !format.json {
        let mut expected_lines = vec![format!(
            "would run {total} spec files: {}",
            shown_command(&plan)
        )];
        expected_lines.extend(save_lines(&sandbox, &plan));
        assert_eq!(lines_of(&dry.stdout), expected_lines);
        return;
    }
    assert_eq!(json_document(&dry.stdout), plan);
    let entries = state_entries(&sandbox);
    let real = mode.run(&command, &sandbox.root, &marker.env);
    assert_eq!(real.exit_code, 0);
    assert_eq!(json_document(&real.stdout)["specFiles"], plan["specFiles"]);
    expect_done_as_planned(&plan, marker.started(), &entries, &state_entries(&sandbox));
}

matrix!(
    #[ignore = "needs Docker, Ruby and Postgres"]
    fr10_map_dry_run_with_a_map,
    fr10_map_dry_run,
    false
);
matrix!(
    #[ignore = "needs Docker, Ruby and Postgres"]
    fr10_map_dry_run_without_a_map_and_with_leftovers,
    fr10_map_dry_run,
    true
);

#[derive(Clone, Copy)]
enum RunState {
    NoMap,
    ModelChanged,
    ModelChangedWithLeftovers,
    NothingAffected,
}

fn change_shelf_item(sandbox: &Sandbox) {
    let original = sandbox.read(SHELF_ITEM);
    sandbox.write(SHELF_ITEM, &format!("{original}\n# change\n"));
}

fn fr10_run_dry_run(mode: RootMode, format: Format, state: RunState) {
    let sandbox = Sandbox::create(SandboxOptions::default());
    let marker = rspec_marker();
    let total = sandbox.selection()["total"].as_u64().unwrap();
    let removes: Vec<String> = match state {
        RunState::NoMap => {
            sandbox.remove(".specmap/map");
            vec![]
        }
        RunState::ModelChanged => {
            change_shelf_item(&sandbox);
            vec![]
        }
        RunState::ModelChangedWithLeftovers => {
            change_shelf_item(&sandbox);
            add_leftovers(&sandbox);
            LEFTOVERS.iter().map(|path| path.to_string()).collect()
        }
        RunState::NothingAffected => {
            let config = sandbox.read(".specmap/specmap.yml");
            sandbox.write(".specmap/specmap.yml", &without_mandatory_globs(&config));
            vec![]
        }
    };
    let selection = sandbox.selection();
    let specs = string_list(&selection["order"]);
    let before = tree_snapshot(&sandbox.root);
    let mut command = vec!["run"];
    command.extend(&format.flags);
    let mut dry_command = command.clone();
    dry_command.push("--dry-run");
    let dry = mode.run(&dry_command, &sandbox.root, &marker.env);
    let plan = plan_document(&sandbox, "run", &marker.env);
    assert_eq!(dry.exit_code, 0);
    assert_eq!(marker.started(), None);
    assert_eq!(tree_snapshot(&sandbox.root), before);
    assert_eq!(plan["dryRun"], true);
    assert_eq!(plan["total"].as_u64().unwrap(), total);
    assert_eq!(plan["full"], selection["full"]);
    assert_eq!(plan["selected"], selection["selected"]);
    assert_eq!(plan.get("fullReason"), selection.get("fullReason"));
    if specs.is_empty() {
        assert!(plan["command"].is_null());
        assert!(string_list(&plan["writes"]).is_empty());
        assert!(string_list(&plan["removes"]).is_empty());
    } else {
        let command_specs = string_list(&plan["command"]);
        assert_eq!(
            command_specs[command_specs.len() - specs.len()..],
            specs[..]
        );
        assert_eq!(string_list(&plan["writes"]), vec![MAP_DIR, TRACES_DIR]);
        let mut planned = string_list(&plan["removes"]);
        planned.sort();
        let mut expected = removes.clone();
        expected.sort();
        assert_eq!(planned, expected);
    }
    if !format.json {
        let why = match selection.get("fullReason") {
            Some(reason) if selection["full"] == true => format!(" ({})", reason.as_str().unwrap()),
            _ => String::new(),
        };
        let expected_lines = if specs.is_empty() {
            vec![format!("no affected specs (0 of {total})")]
        } else {
            let mut lines = vec![format!(
                "would run {} of {total} specs{why}: {}",
                specs.len(),
                shown_command(&plan)
            )];
            lines.extend(save_lines(&sandbox, &plan));
            lines
        };
        assert_eq!(lines_of(&dry.stdout), expected_lines);
        return;
    }
    assert_eq!(json_document(&dry.stdout), plan);
    let entries = state_entries(&sandbox);
    let real = mode.run(&command, &sandbox.root, &marker.env);
    assert_eq!(real.exit_code, 0);
    assert_eq!(string_list(&json_document(&real.stdout)["ran"]), specs);
    expect_done_as_planned(&plan, marker.started(), &entries, &state_entries(&sandbox));
}

fn dry_run_no_map(mode: RootMode, format: Format) {
    fr10_run_dry_run(mode, format, RunState::NoMap)
}

fn dry_run_model_changed(mode: RootMode, format: Format) {
    fr10_run_dry_run(mode, format, RunState::ModelChanged)
}

fn dry_run_model_changed_with_leftovers(mode: RootMode, format: Format) {
    fr10_run_dry_run(mode, format, RunState::ModelChangedWithLeftovers)
}

fn dry_run_nothing_affected(mode: RootMode, format: Format) {
    fr10_run_dry_run(mode, format, RunState::NothingAffected)
}

matrix!(
    #[ignore = "needs Docker, Ruby and Postgres"]
    fr10_run_dry_run_no_map,
    dry_run_no_map
);
matrix!(
    #[ignore = "needs Docker, Ruby and Postgres"]
    fr10_run_dry_run_model_changed,
    dry_run_model_changed
);
matrix!(
    #[ignore = "needs Docker, Ruby and Postgres"]
    fr10_run_dry_run_model_changed_with_leftovers,
    dry_run_model_changed_with_leftovers
);
matrix!(
    #[ignore = "needs Docker, Ruby and Postgres"]
    fr10_run_dry_run_nothing_affected,
    dry_run_nothing_affected
);
