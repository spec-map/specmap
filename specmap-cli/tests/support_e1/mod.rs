#![allow(dead_code)]

use serde_json::Value;
use specmap_test_utilities::{CliResult, Sandbox, specmap};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub const CUSTOM_CONFIG: &str =
    "version: 1\ntest_runner: rspec\nroute_files: [\"config/routes.rb\"]\n";
pub const STATE: &str = ".specmap";
pub const SHELF_ITEM: &str = "app/models/shelf_item.rb";
pub const IGNORE_REASON: &str = "needs Docker, Ruby and Postgres";

#[derive(Clone, Copy)]
pub enum RootMode {
    Plain,
    Relative,
    Absolute,
}

#[derive(Clone)]
pub struct Format {
    pub flags: Vec<&'static str>,
    pub json: bool,
}

pub fn format_for(json: bool, index: usize) -> Format {
    let spellings: [Format; 2] = if json {
        [
            Format {
                flags: vec!["--format=json"],
                json: true,
            },
            Format {
                flags: vec!["--json"],
                json: true,
            },
        ]
    } else {
        [
            Format {
                flags: vec![],
                json: false,
            },
            Format {
                flags: vec!["--format", "pretty"],
                json: false,
            },
        ]
    };
    spellings[index % 2].clone()
}

pub fn no_env() -> BTreeMap<String, String> {
    BTreeMap::new()
}

impl RootMode {
    pub fn run(self, command: &[&str], root: &Path, env: &BTreeMap<String, String>) -> CliResult {
        match self {
            Self::Plain => specmap(command, root, env),
            Self::Relative => {
                let name = root.file_name().unwrap().to_string_lossy().into_owned();
                let mut args = command.to_vec();
                args.extend(["--root", name.as_str()]);
                specmap(&args, root.parent().unwrap(), env)
            }
            Self::Absolute => {
                let flag = format!("--root={}", root.display());
                let mut args = command.to_vec();
                args.push(flag.as_str());
                specmap(&args, &std::env::temp_dir(), env)
            }
        }
    }
}

#[macro_export]
macro_rules! matrix {
    ($(#[$meta:meta])* $name:ident, $case:path $(, $arg:expr)*) => {
        mod $name {
            #[allow(unused_imports)]
            use super::*;
            use $crate::support_e1::{RootMode, format_for};

            $(#[$meta])*
            #[test]
            fn plain_pretty() {
                $case(RootMode::Plain, format_for(false, 0) $(, $arg)*)
            }

            $(#[$meta])*
            #[test]
            fn plain_json() {
                $case(RootMode::Plain, format_for(true, 0) $(, $arg)*)
            }

            $(#[$meta])*
            #[test]
            fn relative_pretty() {
                $case(RootMode::Relative, format_for(false, 1) $(, $arg)*)
            }

            $(#[$meta])*
            #[test]
            fn relative_json() {
                $case(RootMode::Relative, format_for(true, 1) $(, $arg)*)
            }

            $(#[$meta])*
            #[test]
            fn absolute_pretty() {
                $case(RootMode::Absolute, format_for(false, 0) $(, $arg)*)
            }

            $(#[$meta])*
            #[test]
            fn absolute_json() {
                $case(RootMode::Absolute, format_for(true, 1) $(, $arg)*)
            }
        }
    };
}

pub fn json_document(stdout: &str) -> Value {
    assert!(stdout.trim_end().ends_with('}'));
    serde_json::from_str(stdout).unwrap()
}

pub fn error_in(format: &Format, result: &CliResult) -> String {
    if format.json {
        json_document(&result.stdout)["error"]
            .as_str()
            .unwrap()
            .to_string()
    } else {
        result.stderr.clone()
    }
}

pub fn write_config(root: &Path, content: &str) {
    fs::create_dir_all(root.join(STATE)).unwrap();
    fs::write(root.join(".specmap/specmap.yml"), content).unwrap();
}

pub fn canonical(path: &str) -> PathBuf {
    fs::canonicalize(path).unwrap()
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

pub struct StateSnapshot {
    copy: tempfile::TempDir,
    state: PathBuf,
}

impl StateSnapshot {
    pub fn take(sandbox: &Sandbox) -> Self {
        let copy = tempfile::Builder::new()
            .prefix("specmap-state-")
            .tempdir()
            .unwrap();
        let state = sandbox.root.join(STATE);
        copy_dir(&state, &copy.path().join(STATE));
        Self { copy, state }
    }

    pub fn restore(&self) {
        let _ = fs::remove_dir_all(&self.state);
        copy_dir(&self.copy.path().join(STATE), &self.state);
    }
}

pub fn state_entries(sandbox: &Sandbox) -> Vec<String> {
    let dir = sandbox.root.join(STATE);
    let mut entries: Vec<String> = fs::read_dir(&dir)
        .unwrap()
        .map(|entry| {
            let entry = entry.unwrap();
            let suffix = if entry.path().is_dir() { "/" } else { "" };
            format!("{STATE}/{}{suffix}", entry.file_name().to_string_lossy())
        })
        .collect();
    entries.sort();
    entries
}

pub fn sorted_entries(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

pub fn temp_dir(prefix: &str) -> tempfile::TempDir {
    tempfile::Builder::new().prefix(prefix).tempdir().unwrap()
}

pub fn git_init(root: &Path) {
    specmap_test_utilities::git(root, &["init", "-q"]);
}

#[macro_export]
macro_rules! formats {
    ($(#[$meta:meta])* $name:ident, $case:path $(, $arg:expr)*) => {
        mod $name {
            #[allow(unused_imports)]
            use super::*;
            use $crate::support_e1::format_for;

            $(#[$meta])*
            #[test]
            fn pretty() {
                $case(format_for(false, 0) $(, $arg)*)
            }

            $(#[$meta])*
            #[test]
            fn json() {
                $case(format_for(true, 0) $(, $arg)*)
            }
        }
    };
}

pub fn flags_in(help: &str) -> Vec<String> {
    let mut flags: Vec<String> = help
        .lines()
        .map(str::trim)
        .filter(|line| line.starts_with("--"))
        .map(|line| line.split([' ', '=']).next().unwrap().to_string())
        .collect();
    flags.sort();
    flags
}

pub fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| value.to_string()).collect()
}

pub const MAP_DIR: &str = ".specmap/map/";
pub const TRACES_DIR: &str = ".specmap/traces/";
pub const LEFTOVERS: [&str; 3] = [
    ".specmap/baseline.json",
    ".specmap/baseline/",
    ".specmap/map.tmp-1/",
];
pub const TEST_COMMAND: [&str; 3] = ["bundle", "exec", "rspec"];

pub fn add_leftovers(sandbox: &Sandbox) {
    fs::create_dir_all(sandbox.root.join(STATE).join("baseline")).unwrap();
    fs::write(sandbox.root.join(STATE).join("baseline/meta.json"), "{}").unwrap();
    fs::create_dir_all(sandbox.root.join(STATE).join("map.tmp-1")).unwrap();
    fs::write(sandbox.root.join(STATE).join("baseline.json"), "{}").unwrap();
}

pub fn string_list(value: &Value) -> Vec<String> {
    value
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item.as_str().unwrap().to_string())
        .collect()
}

pub fn save_lines(sandbox: &Sandbox, plan: &Value) -> Vec<String> {
    let present = state_entries(sandbox);
    let mut lines: Vec<String> = string_list(&plan["writes"])
        .into_iter()
        .map(|path| {
            let verb = if present.contains(&path) {
                "replace"
            } else {
                "create"
            };
            format!("would {verb} {path}")
        })
        .collect();
    lines.extend(
        string_list(&plan["removes"])
            .into_iter()
            .map(|path| format!("would delete {path}")),
    );
    lines
}

pub fn shown_command(plan: &Value) -> String {
    specmap_engine::rspec::command_line(&string_list(&plan["command"]))
}

pub fn expect_done_as_planned(
    plan: &Value,
    started: Option<Vec<String>>,
    before: &[String],
    after: &[String],
) {
    if plan["command"].is_null() {
        assert_eq!(started, None);
        assert_eq!(after, before);
        return;
    }
    let command = string_list(&plan["command"]);
    assert_eq!(command[..TEST_COMMAND.len()], TEST_COMMAND);
    assert_eq!(started, Some(command[TEST_COMMAND.len()..].to_vec()));
    let mut removed: Vec<String> = before
        .iter()
        .filter(|entry| !after.contains(entry))
        .cloned()
        .collect();
    removed.sort();
    let mut planned = string_list(&plan["removes"]);
    planned.sort();
    assert_eq!(removed, planned);
    for path in string_list(&plan["writes"]) {
        assert!(after.contains(&path));
    }
}

pub fn without_mandatory_globs(config: &str) -> String {
    let mut lines = Vec::new();
    let mut skipping = false;
    for line in config.lines() {
        if line.starts_with("mandatory_test_globs:") {
            lines.push("mandatory_test_globs: []".to_string());
            skipping = true;
        } else if skipping && line.starts_with("  - ") {
            continue;
        } else {
            skipping = false;
            lines.push(line.to_string());
        }
    }
    lines.join("\n") + "\n"
}

pub fn with_secret_env(config: &str, name: &str, secret: &str) -> String {
    config.replacen("env:\n", &format!("env:\n  {name}: {secret}\n"), 1)
}

pub fn lines_of(stdout: &str) -> Vec<String> {
    specmap_test_utilities::lines(stdout)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogLine {
    pub level: String,
    pub pid: String,
    pub topic: Option<String>,
    pub message: String,
}

pub fn parse_log_line(line: &str) -> Option<LogLine> {
    let (stamp, rest) = line.split_once(' ')?;
    let shape: Vec<char> = stamp.chars().collect();
    let digits = [0, 1, 2, 3, 5, 6, 8, 9, 11, 12, 14, 15, 17, 18];
    let separators = [
        (4, '-'),
        (7, '-'),
        (10, 'T'),
        (13, ':'),
        (16, ':'),
        (19, 'Z'),
    ];
    let stamp_ok = shape.len() == 20
        && digits.iter().all(|&i| shape[i].is_ascii_digit())
        && separators.iter().all(|&(i, c)| shape[i] == c);
    if !stamp_ok {
        return None;
    }
    let (level, rest) = rest.split_once(' ')?;
    if !["ERROR", "WARN", "INFO", "DEBUG"].contains(&level) {
        return None;
    }
    let (pid, rest) = rest.split_once("] ")?;
    let pid = pid.strip_prefix("[P")?;
    if pid.is_empty() || !pid.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let (name, rest) = rest.split_once(" (")?;
    let (memory, message) = rest.split_once(" MB): ")?;
    let (whole, fraction) = memory.split_once('.')?;
    if fraction.len() != 1
        || !whole
            .chars()
            .chain(fraction.chars())
            .all(|c| c.is_ascii_digit())
    {
        return None;
    }
    let topic = match name {
        "specmap" => None,
        other => Some(other.strip_prefix("specmap::")?.to_string()),
    };
    Some(LogLine {
        level: level.to_string(),
        pid: pid.to_string(),
        topic,
        message: message.to_string(),
    })
}

pub fn log_lines(dir: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(dir) else {
        return vec![];
    };
    let mut files: Vec<PathBuf> = entries.map(|entry| entry.unwrap().path()).collect();
    files.sort();
    files
        .iter()
        .flat_map(|file| {
            fs::read_to_string(file)
                .unwrap()
                .trim()
                .lines()
                .map(str::to_string)
                .collect::<Vec<_>>()
        })
        .collect()
}

pub fn added(before: &[String], after: &[String]) -> Vec<String> {
    after[before.len()..].to_vec()
}

pub fn logs_dir(root: &Path) -> PathBuf {
    root.join(STATE).join("logs")
}

pub fn expect_one_run(lines: &[String], command: &str, outcome: impl Fn(&[String]) -> bool) {
    assert!(lines.len() > 1);
    let parsed: Vec<LogLine> = lines
        .iter()
        .map(|line| parse_log_line(line).unwrap())
        .collect();
    let mut pids: Vec<&String> = parsed.iter().map(|line| &line.pid).collect();
    pids.dedup();
    assert_eq!(pids.len(), 1);
    assert_eq!(parsed[0].level, "INFO");
    assert_eq!(parsed[0].message, format!("Executing command: {command}"));
    assert!(outcome(&lines[lines.len() - 2..]));
}

pub const SECRET_DEBUG: &str = "do-not-log-4815162342";
pub const DEBUG_TOPICS: [&str; 10] = [
    "root",
    "config",
    "map",
    "inventory",
    "ruby",
    "selection",
    "rspec",
    "traces",
    "save",
    "init",
];

fn is_number(token: &str) -> bool {
    let (whole, fraction) = token.split_once('.').unwrap_or((token, "0"));
    !whole.is_empty()
        && !fraction.is_empty()
        && whole.chars().all(|c| c.is_ascii_digit())
        && fraction.chars().all(|c| c.is_ascii_digit())
}

pub fn normalized(output: &str) -> String {
    output
        .split('\n')
        .map(|line| {
            let tokens: Vec<&str> = line.split(' ').collect();
            let mut out: Vec<String> = Vec::new();
            let mut index = 0;
            while index < tokens.len() {
                let next = tokens.get(index + 1).copied().unwrap_or("");
                if is_number(tokens[index]) && next.starts_with("second") {
                    let rest = next
                        .strip_prefix("seconds")
                        .or_else(|| next.strip_prefix("second"))
                        .unwrap();
                    out.push("N".to_string());
                    out.push(format!("seconds{rest}"));
                    index += 2;
                } else {
                    out.push(tokens[index].to_string());
                    index += 1;
                }
            }
            out.join(" ")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn debug_lines(stderr: &str) -> Vec<String> {
    stderr
        .lines()
        .filter(|line| line.starts_with("debug "))
        .map(str::to_string)
        .collect()
}

pub fn other_lines(stderr: &str) -> Vec<String> {
    let mut lines: Vec<String> = normalized(stderr)
        .replace('.', "")
        .lines()
        .filter(|line| !line.trim().is_empty() && !line.starts_with("debug "))
        .map(str::to_string)
        .collect();
    lines.sort();
    lines
}

pub fn topic_of_debug_line(line: &str) -> String {
    line.split(' ')
        .nth(2)
        .unwrap()
        .trim_end_matches(':')
        .to_string()
}

pub fn topics(stderr: &str) -> std::collections::BTreeSet<String> {
    debug_lines(stderr)
        .iter()
        .map(|line| topic_of_debug_line(line))
        .collect()
}

pub fn is_debug_line(line: &str) -> bool {
    let Some(rest) = line.strip_prefix("debug +") else {
        return false;
    };
    let Some((elapsed, rest)) = rest.split_once("ms ") else {
        return false;
    };
    let Some((topic, message)) = rest.split_once(": ") else {
        return false;
    };
    !elapsed.is_empty()
        && elapsed.chars().all(|c| c.is_ascii_digit())
        && DEBUG_TOPICS.contains(&topic)
        && !message.is_empty()
}

pub fn expect_same_result(plain: &CliResult, debug: &CliResult) {
    assert_eq!(debug.exit_code, plain.exit_code);
    assert_eq!(normalized(&debug.stdout), normalized(&plain.stdout));
    assert!(debug_lines(&plain.stderr).is_empty());
    assert_eq!(other_lines(&debug.stderr), other_lines(&plain.stderr));
    let lines = debug_lines(&debug.stderr);
    assert!(!lines.is_empty());
    assert!(lines.iter().all(|line| is_debug_line(line)));
    assert!(!format!("{}{}", debug.stdout, debug.stderr).contains(SECRET_DEBUG));
}

pub fn map_files(sandbox: &Sandbox) -> BTreeMap<String, Value> {
    let dir = sandbox.root.join(STATE).join("map");
    fs::read_dir(dir)
        .unwrap()
        .map(|entry| {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            let mut value: Value =
                serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
            if name == "meta.json" {
                value["createdAt"] = Value::from("time");
                for entry in value["history"].as_array_mut().unwrap() {
                    entry["at"] = Value::from("time");
                }
            }
            (name, value)
        })
        .collect()
}

pub fn trace_count(sandbox: &Sandbox) -> usize {
    fs::read_dir(sandbox.root.join(STATE).join("traces"))
        .unwrap()
        .count()
}
