mod support_e1;

use specmap_test_utilities::{Sandbox, SandboxOptions, specmap};
use std::collections::BTreeMap;
use std::fs;
use support_e1::{
    SHELF_ITEM, STATE, StateSnapshot, added, expect_one_run, log_lines, logs_dir, no_env,
    parse_log_line, sorted_entries, temp_dir, with_secret_env, write_config,
};

const SECRET: &str = "never-in-a-log-2718";

fn only_log_file_name(dir: &std::path::Path) -> bool {
    let names = sorted_entries(dir);
    names.len() == 1 && names[0].starts_with("specmap-") && names[0].ends_with(".log")
}

#[test]
fn init_creates_the_log_folder_and_logs_itself_there() {
    let root = temp_dir("specmap-init-logs-");
    let result = specmap(&["init"], root.path(), &no_env());
    let dir = logs_dir(root.path());
    let lines = log_lines(&dir);
    assert_eq!(result.exit_code, 0);
    assert!(only_log_file_name(&dir));
    expect_one_run(&lines, "specmap init", |tail| {
        tail[1].contains("Command executed successfully in ")
            && tail[1].ends_with("s: specmap init")
    });
    assert!(lines.iter().any(|line| {
        let parsed = parse_log_line(line).unwrap();
        parsed.level == "INFO"
            && parsed.topic.as_deref() == Some("init")
            && parsed.message.starts_with("Wrote ")
            && parsed.message.ends_with("specmap.yml")
    }));
}

#[test]
fn init_dry_run_creates_nothing() {
    let root = temp_dir("specmap-init-logs-");
    let result = specmap(&["init", "--dry-run"], root.path(), &no_env());
    assert_eq!(result.exit_code, 0);
    assert!(sorted_entries(root.path()).is_empty());
}

#[test]
fn a_failing_init_logs_an_error_with_its_exit_code_and_message() {
    let root = temp_dir("specmap-init-logs-");
    write_config(root.path(), "test_runner: rspec\n");
    let result = specmap(&["init"], root.path(), &no_env());
    let lines = log_lines(&logs_dir(root.path()));
    assert_eq!(result.exit_code, 2);
    expect_one_run(&lines, "specmap init", |tail| {
        tail[0].contains(" ERROR ")
            && tail[0].contains("Command failed in ")
            && tail[0].ends_with("with exit code 2: specmap init")
            && tail[1].contains(" ERROR ")
            && tail[1].ends_with("exists (use --force)")
    });
}

#[test]
fn init_still_succeeds_when_the_log_folder_cannot_be_created_with_one_warning() {
    let root = temp_dir("specmap-init-logs-");
    fs::create_dir(root.path().join(STATE)).unwrap();
    fs::write(
        logs_dir(root.path()),
        "a file where the log folder should be",
    )
    .unwrap();
    let result = specmap(&["init"], root.path(), &no_env());
    let warnings: Vec<&str> = result.stderr.trim().lines().collect();
    assert_eq!(result.exit_code, 0);
    assert!(result.stdout.starts_with("wrote "));
    assert_eq!(warnings.len(), 1);
    assert!(warnings[0].starts_with("specmap: could not write to "));
    assert!(warnings[0].contains("/logs/specmap-"));
}

#[test]
fn version_creates_no_log() {
    let root = temp_dir("specmap-init-logs-");
    let result = specmap(&["version"], root.path(), &no_env());
    assert_eq!(result.exit_code, 0);
    assert!(sorted_entries(root.path()).is_empty());
}

#[test]
fn a_bad_root_creates_no_log() {
    let root = temp_dir("specmap-init-logs-");
    let missing = root.path().join("missing");
    let result = specmap(
        &["map", "--root", missing.to_str().unwrap()],
        root.path(),
        &no_env(),
    );
    assert_eq!(result.exit_code, 1);
    assert!(sorted_entries(root.path()).is_empty());
}

struct LoggedProject {
    sandbox: Sandbox,
    snapshot: StateSnapshot,
    original: String,
}

impl LoggedProject {
    fn create() -> Self {
        let sandbox = Sandbox::create(SandboxOptions::default());
        let config = sandbox.read(".specmap/specmap.yml");
        sandbox.write(
            ".specmap/specmap.yml",
            &with_secret_env(&config, "SEL_LOG_SECRET", SECRET),
        );
        sandbox.record();
        let snapshot = StateSnapshot::take(&sandbox);
        let original = sandbox.read(SHELF_ITEM);
        Self {
            sandbox,
            snapshot,
            original,
        }
    }

    fn logs(&self) -> Vec<String> {
        log_lines(&logs_dir(&self.sandbox.root))
    }

    fn cli(&self, args: &[&str]) -> specmap_test_utilities::CliResult {
        let root = self.sandbox.root.to_string_lossy().into_owned();
        let mut full = args.to_vec();
        full.extend(["--root", root.as_str()]);
        specmap(&full, &self.sandbox.root, &no_env())
    }

    fn change_model(&self) {
        self.sandbox
            .write(SHELF_ITEM, &format!("{}\n# change\n", self.original));
    }
}

fn logs_a_whole_run(command: &str, steps: &[&str]) {
    let project = LoggedProject::create();
    project.change_model();
    let before = project.logs();
    let result = project.cli(&[command]);
    let lines = added(&before, &project.logs());
    let root = project.sandbox.root.display();
    assert_eq!(result.exit_code, 0);
    expect_one_run(
        &lines,
        &format!("specmap {command} --root {root}"),
        |tail| {
            tail[1].contains(" INFO ")
                && tail[1].contains("Command executed successfully in ")
                && tail[1].contains("s: specmap ")
        },
    );
    let parsed: Vec<_> = lines
        .iter()
        .map(|line| parse_log_line(line).unwrap())
        .collect();
    for step in steps {
        assert!(
            parsed
                .iter()
                .any(|line| line.level == "INFO" && line.topic.as_deref() == Some(*step))
        );
    }
    assert!(parsed.iter().all(|line| line.level != "DEBUG"));
    assert!(!lines.join("\n").contains(SECRET));
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn map_logs_a_whole_run_one_line_per_main_step() {
    logs_a_whole_run("map", &["config", "map", "selection", "rspec", "save"]);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn run_logs_a_whole_run_one_line_per_main_step() {
    logs_a_whole_run("run", &["config", "map", "selection", "rspec", "save"]);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn plan_logs_a_whole_run_one_line_per_main_step() {
    logs_a_whole_run("plan", &["config", "map", "selection"]);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_full_run_logs_a_warning_with_its_reason_and_why_there_was_no_map() {
    let project = LoggedProject::create();
    project
        .sandbox
        .write(".specmap/map/meta.json", "{\"version\":6}");
    let before = project.logs();
    let result = project.cli(&["plan"]);
    let lines = added(&before, &project.logs());
    assert_eq!(result.exit_code, 0);
    assert!(lines.iter().any(|line| {
        let parsed = parse_log_line(line).unwrap();
        parsed.level == "WARN"
            && parsed.topic.as_deref() == Some("map")
            && parsed.message == "No map: meta.json version 6, expected 8"
    }));
    assert!(lines.iter().any(|line| {
        let parsed = parse_log_line(line).unwrap();
        parsed.level == "WARN"
            && parsed.topic.as_deref() == Some("selection")
            && parsed.message == "Full run: no map recorded"
    }));
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_run_whose_specs_fail_logs_a_warning_with_the_exit_code() {
    let project = LoggedProject::create();
    let spec = "spec/lib/csv_exporter_spec.rb";
    let content = project.sandbox.read(spec);
    project.sandbox.write(
        spec,
        &format!("{content}\nRSpec.describe 'broken' do\n  it {{ expect(1).to eq(2) }}\nend\n"),
    );
    let before = project.logs();
    let result = project.cli(&["run"]);
    let lines = added(&before, &project.logs());
    let last = parse_log_line(lines.last().unwrap()).unwrap();
    assert_eq!(result.exit_code, 1);
    assert_eq!(last.level, "WARN");
    assert!(
        last.message
            .starts_with("Command finished with exit code 1 in ")
    );
    assert!(last.message.contains("s: specmap run"));
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn debug_writes_the_same_lines_it_prints_on_stderr() {
    let project = LoggedProject::create();
    project.snapshot.restore();
    let before = project.logs();
    let result = project.cli(&["run", "--debug"]);
    assert_eq!(result.exit_code, 0);
    let printed: Vec<String> = result
        .stderr
        .lines()
        .filter(|line| line.starts_with("debug "))
        .map(|line| {
            let rest = line.splitn(3, ' ').nth(2).unwrap();
            format!("specmap::{rest}")
        })
        .collect();
    let logged: Vec<String> = added(&before, &project.logs())
        .iter()
        .map(|line| parse_log_line(line).unwrap())
        .filter(|line| line.level == "DEBUG")
        .map(|line| format!("specmap::{}: {}", line.topic.unwrap(), line.message))
        .collect();
    assert!(!logged.is_empty());
    assert_eq!(logged, printed);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn two_commands_append_to_the_same_file_each_line_naming_its_own_process() {
    let project = LoggedProject::create();
    let before = project.logs();
    let root = project.sandbox.root.to_string_lossy().into_owned();
    let first_root = root.clone();
    let cwd = project.sandbox.root.clone();
    let second_cwd = cwd.clone();
    let first = std::thread::spawn(move || {
        specmap(&["plan", "--root", &first_root], &cwd, &BTreeMap::new())
    });
    let second = std::thread::spawn(move || {
        specmap(
            &["plan", "--json", "--root", &root],
            &second_cwd,
            &BTreeMap::new(),
        )
    });
    first.join().unwrap();
    second.join().unwrap();
    let parsed: Vec<_> = added(&before, &project.logs())
        .iter()
        .map(|line| parse_log_line(line).unwrap())
        .collect();
    let mut pids: Vec<String> = parsed.iter().map(|line| line.pid.clone()).collect();
    pids.sort();
    pids.dedup();
    let firsts: Vec<_> = pids
        .iter()
        .map(|pid| parsed.iter().find(|line| &line.pid == pid).unwrap())
        .collect();
    let lasts: Vec<_> = pids
        .iter()
        .map(|pid| parsed.iter().rfind(|line| &line.pid == pid).unwrap())
        .collect();
    assert_eq!(pids.len(), 2);
    assert!(
        firsts
            .iter()
            .all(|line| line.message.starts_with("Executing command: specmap plan"))
    );
    assert!(
        lasts
            .iter()
            .all(|line| line.message.starts_with("Command executed successfully"))
    );
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_missing_log_folder_is_recreated() {
    let project = LoggedProject::create();
    fs::remove_dir_all(logs_dir(&project.sandbox.root)).unwrap();
    let result = project.cli(&["plan"]);
    assert_eq!(result.exit_code, 0);
    assert!(only_log_file_name(&logs_dir(&project.sandbox.root)));
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_log_that_cannot_be_written_changes_nothing_but_one_warning_on_stderr() {
    let project = LoggedProject::create();
    let plain = project.cli(&["plan", "--json"]);
    let dir = logs_dir(&project.sandbox.root);
    fs::remove_dir_all(&dir).unwrap();
    fs::write(&dir, "a file where the folder should be").unwrap();
    let blocked = project.cli(&["plan", "--json"]);
    fs::remove_file(&dir).unwrap();
    let warnings: Vec<&str> = blocked
        .stderr
        .trim()
        .lines()
        .filter(|line| !plain.stderr.contains(line))
        .collect();
    assert_eq!(blocked.exit_code, plain.exit_code);
    assert_eq!(blocked.stdout, plain.stdout);
    assert_eq!(warnings.len(), 1);
    assert!(warnings[0].starts_with("specmap: could not write to "));
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_dry_run_writes_nothing_to_the_log() {
    let project = LoggedProject::create();
    let before = project.logs();
    let map = project.cli(&["map", "--dry-run"]);
    let run = project.cli(&["run", "--dry-run"]);
    let plan = project.cli(&["plan", "--dry-run"]);
    assert_eq!([map.exit_code, run.exit_code, plan.exit_code], [0, 0, 0]);
    assert_eq!(project.logs(), before);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn log_files_never_count_as_changed_files() {
    let project = LoggedProject::create();
    let result = project.cli(&["plan", "--json"]);
    let document: serde_json::Value = serde_json::from_str(&result.stdout).unwrap();
    assert_eq!(document["changedFiles"], serde_json::json!([]));
}
