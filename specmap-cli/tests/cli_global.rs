mod support_e1;

use specmap_config::{DEFAULT_CONFIG_YAML, STATE_GITIGNORE_CONTENT};
use specmap_core::ruby_version::MINIMUM_RUBY;
use specmap_core::types::MAP_VERSION;
use specmap_test_utilities::{Sandbox, SandboxOptions, specmap, specmap_bin};
use std::fs;
use support_e1::{
    CUSTOM_CONFIG, Format, RootMode, error_in, flags_in, json_document, no_env, sorted_entries,
    strings, temp_dir, write_config,
};

fn run_in_temp(args: &[&str]) -> specmap_test_utilities::CliResult {
    specmap(args, &std::env::temp_dir(), &no_env())
}

#[test]
fn help_lists_every_command_and_nothing_else() {
    let result = run_in_temp(&["--help"]);
    let mut listed: Vec<String> = result
        .stdout
        .lines()
        .skip_while(|line| *line != "Commands:")
        .skip(1)
        .take_while(|line| !line.is_empty())
        .filter(|line| line.starts_with("  ") && !line.starts_with("   "))
        .map(|line| line.split_whitespace().next().unwrap().to_string())
        .collect();
    listed.sort();
    assert_eq!(result.exit_code, 0);
    assert_eq!(
        listed,
        strings(&["help", "init", "map", "plan", "run", "version"])
    );
}

#[test]
fn an_unknown_command_is_rejected() {
    let result = run_in_temp(&["frob"]);
    assert_eq!(result.exit_code, 2);
    assert!(result.stderr.contains("unrecognized subcommand 'frob'"));
}

fn documents_exactly(command: &str, expected: &[&str]) {
    let result = run_in_temp(&[command, "--help"]);
    assert_eq!(result.exit_code, 0);
    assert!(result.stdout.contains(&format!("Usage: specmap {command}")));
    assert_eq!(flags_in(&result.stdout), strings(expected));
}

#[test]
fn init_documents_exactly_its_flags() {
    documents_exactly(
        "init",
        &[
            "--debug",
            "--dry-run",
            "--force",
            "--format",
            "--json",
            "--root",
        ],
    );
}

#[test]
fn map_documents_exactly_its_flags() {
    documents_exactly(
        "map",
        &[
            "--debug",
            "--dry-run",
            "--format",
            "--json",
            "--root",
            "--server",
            "--server-branch",
        ],
    );
}

#[test]
fn plan_documents_exactly_its_flags() {
    documents_exactly(
        "plan",
        &[
            "--dry-run",
            "--format",
            "--json",
            "--root",
            "--server",
            "--server-branch",
        ],
    );
}

#[test]
fn run_documents_exactly_its_flags() {
    documents_exactly(
        "run",
        &[
            "--debug",
            "--dry-run",
            "--format",
            "--json",
            "--root",
            "--shadow",
            "--untraced",
        ],
    );
}

#[test]
fn version_documents_exactly_its_flags() {
    documents_exactly("version", &["--dry-run", "--format", "--json"]);
}

fn rejects_an_unknown_flag(format: Format, command: &str) {
    let mut args = vec![command];
    args.extend(&format.flags);
    args.push("--bogus");
    let result = run_in_temp(&args);
    assert_eq!(result.exit_code, 2);
    assert!(error_in(&format, &result).contains("unexpected argument '--bogus' found"));
}

formats!(
    init_rejects_an_unknown_flag,
    rejects_an_unknown_flag,
    "init"
);
formats!(map_rejects_an_unknown_flag, rejects_an_unknown_flag, "map");
formats!(
    plan_rejects_an_unknown_flag,
    rejects_an_unknown_flag,
    "plan"
);
formats!(run_rejects_an_unknown_flag, rejects_an_unknown_flag, "run");
formats!(
    version_rejects_an_unknown_flag,
    rejects_an_unknown_flag,
    "version"
);

fn rejects_json_with_format(command: &str, flags: &[&str]) {
    let mut args = vec![command];
    args.extend(flags);
    let result = run_in_temp(&args);
    assert_eq!(result.exit_code, 2);
    assert!(
        json_document(&result.stdout)["error"]
            .as_str()
            .unwrap()
            .contains("cannot be used with")
    );
}

#[test]
fn init_rejects_json_then_format() {
    rejects_json_with_format("init", &["--json", "--format", "pretty"]);
}

#[test]
fn map_rejects_json_then_format() {
    rejects_json_with_format("map", &["--json", "--format", "pretty"]);
}

#[test]
fn plan_rejects_format_then_json() {
    rejects_json_with_format("plan", &["--format=json", "--json"]);
}

#[test]
fn run_rejects_format_then_json() {
    rejects_json_with_format("run", &["--format=json", "--json"]);
}

#[test]
fn version_rejects_json_then_format() {
    rejects_json_with_format("version", &["--json", "--format", "pretty"]);
}

fn rejects_an_unknown_format(command: &str) {
    let result = run_in_temp(&[command, "--format", "xml"]);
    assert_eq!(result.exit_code, 2);
    assert!(
        result
            .stderr
            .contains("invalid value 'xml' for '--format <FORMAT>'")
    );
    assert!(result.stderr.contains("possible values: pretty, json"));
}

#[test]
fn init_rejects_an_unknown_format() {
    rejects_an_unknown_format("init");
}

#[test]
fn map_rejects_an_unknown_format() {
    rejects_an_unknown_format("map");
}

#[test]
fn plan_rejects_an_unknown_format() {
    rejects_an_unknown_format("plan");
}

#[test]
fn run_rejects_an_unknown_format() {
    rejects_an_unknown_format("run");
}

#[test]
fn version_rejects_an_unknown_format() {
    rejects_an_unknown_format("version");
}

#[test]
fn the_binary_is_where_the_helpers_expect_it() {
    assert!(specmap_bin().exists());
}

fn fails_on_a_missing_folder(format: Format, command: &str) {
    let base = temp_dir("specmap-bad-root-");
    let missing = base.path().join("missing");
    let before = sorted_entries(base.path());
    let mut args = vec![command];
    args.extend(&format.flags);
    args.extend(["--root", missing.to_str().unwrap()]);
    let result = run_in_temp(&args);
    let message = error_in(&format, &result);
    assert_eq!(result.exit_code, 1);
    assert!(message.contains("missing: no such folder ("));
    assert!(!(result.stdout.clone() + &result.stderr).contains("panicked"));
    assert_eq!(sorted_entries(base.path()), before);
}

fn fails_on_a_file(format: Format, command: &str) {
    let base = temp_dir("specmap-bad-root-");
    let file = base.path().join("file");
    fs::write(&file, "").unwrap();
    let before = sorted_entries(base.path());
    let mut args = vec![command];
    args.extend(&format.flags);
    args.extend(["--root", file.to_str().unwrap()]);
    let result = run_in_temp(&args);
    assert_eq!(result.exit_code, 1);
    assert!(error_in(&format, &result).contains("file: not a folder ("));
    assert_eq!(sorted_entries(base.path()), before);
}

fn fails_outside_git(format: Format, command: &str) {
    let base = temp_dir("specmap-bad-root-");
    let before = sorted_entries(base.path());
    let mut args = vec![command];
    args.extend(&format.flags);
    args.extend(["--root", base.path().to_str().unwrap()]);
    let result = run_in_temp(&args);
    assert_eq!(result.exit_code, 1);
    assert!(error_in(&format, &result).contains("not inside a git repository ("));
    assert!(error_in(&format, &result).contains("specmap lists the project's files with git."));
    assert_eq!(sorted_entries(base.path()), before);
}

formats!(init_missing_folder, fails_on_a_missing_folder, "init");
formats!(map_missing_folder, fails_on_a_missing_folder, "map");
formats!(plan_missing_folder, fails_on_a_missing_folder, "plan");
formats!(run_missing_folder, fails_on_a_missing_folder, "run");
formats!(init_file_root, fails_on_a_file, "init");
formats!(map_file_root, fails_on_a_file, "map");
formats!(plan_file_root, fails_on_a_file, "plan");
formats!(run_file_root, fails_on_a_file, "run");
formats!(map_outside_git, fails_outside_git, "map");
formats!(plan_outside_git, fails_outside_git, "plan");
formats!(run_outside_git, fails_outside_git, "run");

#[test]
fn a_json_error_leaves_stderr_empty() {
    let base = temp_dir("specmap-bad-root-");
    let result = run_in_temp(&[
        "plan",
        "--json",
        "--root",
        base.path().join("missing").to_str().unwrap(),
    ]);
    assert_eq!(result.stderr, "");
}

fn init_case(mode: RootMode, format: Format, force: bool, existing: bool) {
    let root = temp_dir("specmap-init-");
    if existing {
        write_config(root.path(), CUSTOM_CONFIG);
    }
    let config = root.path().join(".specmap/specmap.yml");
    let mut command = vec!["init"];
    command.extend(&format.flags);
    if force {
        command.push("--force");
    }
    let result = mode.run(&command, root.path(), &no_env());
    if existing && !force {
        assert_eq!(result.exit_code, 2);
        assert!(error_in(&format, &result).contains("specmap.yml exists (use --force)"));
        assert_eq!(fs::read_to_string(&config).unwrap(), CUSTOM_CONFIG);
        return;
    }
    assert_eq!(result.exit_code, 0);
    assert_eq!(fs::read_to_string(&config).unwrap(), DEFAULT_CONFIG_YAML);
}

fn init_reports(mode: RootMode, format: Format, existing: bool) {
    let root = temp_dir("specmap-init-");
    if existing {
        write_config(root.path(), CUSTOM_CONFIG);
    }
    let mut command = vec!["init", "--force"];
    command.extend(&format.flags);
    let result = mode.run(&command, root.path(), &no_env());
    let printed = if format.json {
        let document = json_document(&result.stdout);
        assert_eq!(document["overwritten"], existing);
        document["path"].as_str().unwrap().to_string()
    } else {
        result
            .stdout
            .trim_end()
            .strip_prefix("wrote ")
            .unwrap()
            .to_string()
    };
    assert_eq!(
        fs::canonicalize(printed).unwrap(),
        fs::canonicalize(root.path().join(".specmap/specmap.yml")).unwrap()
    );
}

matrix!(init_fresh, init_case, false, false);
matrix!(init_fresh_forced, init_case, true, false);
matrix!(init_existing_refused, init_case, false, true);
matrix!(init_existing_forced, init_case, true, true);
matrix!(init_reports_a_new_file, init_reports, false);
matrix!(init_reports_an_overwrite, init_reports, true);

#[test]
fn init_json_has_exactly_the_path_and_overwritten_keys() {
    let root = temp_dir("specmap-init-");
    let result = specmap(&["init", "--json"], root.path(), &no_env());
    let mut keys: Vec<String> = json_document(&result.stdout)
        .as_object()
        .unwrap()
        .keys()
        .cloned()
        .collect();
    keys.sort();
    assert_eq!(keys, strings(&["overwritten", "path"]));
}

#[test]
fn init_twice_keeps_the_first_file_and_refuses_the_second_write() {
    let root = temp_dir("specmap-init-");
    let first = specmap(&["init"], root.path(), &no_env());
    write_config(root.path(), CUSTOM_CONFIG);
    let second = specmap(&["init"], root.path(), &no_env());
    assert_eq!(first.exit_code, 0);
    assert_eq!(second.exit_code, 2);
    assert_eq!(
        fs::read_to_string(root.path().join(".specmap/specmap.yml")).unwrap(),
        CUSTOM_CONFIG
    );
}

#[test]
fn init_writes_a_state_gitignore_so_git_sees_only_the_config_and_the_ignore_file() {
    let root = temp_dir("specmap-init-");
    specmap_test_utilities::git(root.path(), &["init", "-q"]);
    let result = specmap(&["init"], root.path(), &no_env());
    fs::write(root.path().join(".specmap/map.json"), "{}").unwrap();
    let status = specmap_test_utilities::git(root.path(), &["status", "--porcelain", "-uall"]);
    let mut shown: Vec<&str> = status.lines().collect();
    shown.sort();
    assert_eq!(result.exit_code, 0);
    assert_eq!(
        fs::read_to_string(root.path().join(".specmap/.gitignore")).unwrap(),
        STATE_GITIGNORE_CONTENT
    );
    assert_eq!(
        shown,
        vec!["?? .specmap/.gitignore", "?? .specmap/specmap.yml"]
    );
}

#[test]
fn init_keeps_an_existing_state_gitignore_even_with_force() {
    let root = temp_dir("specmap-init-");
    write_config(root.path(), CUSTOM_CONFIG);
    fs::write(root.path().join(".specmap/.gitignore"), "mine\n").unwrap();
    let result = specmap(&["init", "--force"], root.path(), &no_env());
    assert_eq!(result.exit_code, 0);
    assert_eq!(
        fs::read_to_string(root.path().join(".specmap/.gitignore")).unwrap(),
        "mine\n"
    );
}

#[test]
fn init_with_an_unknown_flag_writes_nothing() {
    let root = temp_dir("specmap-init-");
    let result = specmap(&["init", "--bogus"], root.path(), &no_env());
    assert_eq!(result.exit_code, 2);
    assert!(!root.path().join(".specmap").exists());
}

fn version_output(format: Format, dry_run: bool) {
    let empty = temp_dir("specmap-version-");
    let mut command = vec!["version"];
    command.extend(&format.flags);
    if dry_run {
        command.push("--dry-run");
    }
    let result = specmap(&command, empty.path(), &no_env());
    assert_eq!(result.exit_code, 0);
    assert_eq!(result.stderr, "");
    assert!(sorted_entries(empty.path()).is_empty());
    if format.json {
        assert_eq!(
            json_document(&result.stdout),
            serde_json::json!({
                "version": env!("CARGO_PKG_VERSION"),
                "mapVersion": MAP_VERSION,
                "minimumRuby": MINIMUM_RUBY,
                "platform": std::env::consts::OS,
                "arch": std::env::consts::ARCH,
            })
        );
    } else {
        assert_eq!(
            result.stdout,
            format!(
                "specmap/{} {}-{}\n",
                env!("CARGO_PKG_VERSION"),
                std::env::consts::OS,
                std::env::consts::ARCH
            )
        );
    }
}

fn fr11_version_documented_output(format: Format) {
    version_output(format, false)
}

fn fr11_version_dry_run_documented_output(format: Format) {
    version_output(format, true)
}

formats!(
    fr11_version_prints_the_documented_output,
    fr11_version_documented_output
);
formats!(
    fr11_version_with_dry_run_prints_the_same,
    fr11_version_dry_run_documented_output
);

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr11_version_from_a_project_with_a_map_writes_nothing() {
    let sandbox = Sandbox::create(SandboxOptions::default());
    let meta = sandbox.read_if_present(".specmap/map/meta.json");
    let before = sorted_entries(&sandbox.root);
    let result = specmap(&["version", "--json"], &sandbox.root, &no_env());
    assert_eq!(result.exit_code, 0);
    assert_eq!(result.stderr, "");
    assert_eq!(
        json_document(&result.stdout)["mapVersion"],
        sandbox.test_map().meta.version
    );
    assert_eq!(sorted_entries(&sandbox.root), before);
    assert_eq!(sandbox.read_if_present(".specmap/map/meta.json"), meta);
}
