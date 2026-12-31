#![allow(dead_code)]

use serde_json::Value;
use specmap_test_utilities::{CliResult, Sandbox, specmap};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub const STATE: &str = ".specmap";

pub const MANDATORY: [&str; 2] = [
    "spec/config/yaml_files_spec.rb",
    "spec/policies/every_policy_has_a_spec_spec.rb",
];

pub const SHELF_ITEM_DEPENDENTS: [&str; 4] = [
    "spec/models/shelf_spec.rb",
    "spec/services/shelves/add_item_spec.rb",
    "spec/requests/api/shelf_items_spec.rb",
    "spec/preloaders/shelves/items_preloader_spec.rb",
];

#[derive(Clone, Copy)]
pub enum RootMode {
    FromProject,
    RelativeRoot,
    AbsoluteRootFromElsewhere,
}

pub const ROOT_MODES: [RootMode; 3] = [
    RootMode::FromProject,
    RootMode::RelativeRoot,
    RootMode::AbsoluteRootFromElsewhere,
];

impl RootMode {
    pub fn name(self) -> &'static str {
        match self {
            Self::FromProject => "without --root, from the project",
            Self::RelativeRoot => "with a relative --root",
            Self::AbsoluteRootFromElsewhere => "with an absolute --root=, from elsewhere",
        }
    }

    pub fn run(self, command: &[&str], root: &Path) -> CliResult {
        let env = BTreeMap::new();
        match self {
            Self::FromProject => specmap(command, root, &env),
            Self::RelativeRoot => {
                let name = root.file_name().unwrap().to_string_lossy().into_owned();
                let mut args = command.to_vec();
                args.extend(["--root", name.as_str()]);
                specmap(&args, root.parent().unwrap(), &env)
            }
            Self::AbsoluteRootFromElsewhere => {
                let root_flag = format!("--root={}", root.display());
                let mut args = command.to_vec();
                args.push(root_flag.as_str());
                specmap(&args, &std::env::temp_dir(), &env)
            }
        }
    }
}

#[derive(Clone, Copy)]
pub struct FormatMode {
    pub name: &'static str,
    pub flags: &'static [&'static str],
    pub json: bool,
}

pub const FORMAT_MODES: [FormatMode; 4] = [
    FormatMode {
        name: "default format",
        flags: &[],
        json: false,
    },
    FormatMode {
        name: "--format pretty",
        flags: &["--format", "pretty"],
        json: false,
    },
    FormatMode {
        name: "--format=json",
        flags: &["--format=json"],
        json: true,
    },
    FormatMode {
        name: "--json",
        flags: &["--json"],
        json: true,
    },
];

pub fn format_for(json: bool, index: usize) -> FormatMode {
    let spellings: Vec<FormatMode> = FORMAT_MODES
        .iter()
        .copied()
        .filter(|mode| mode.json == json)
        .collect();
    spellings[index % spellings.len()]
}

pub fn command_with<'a>(command: &[&'a str], flags: &[&'a str]) -> Vec<&'a str> {
    let mut all = command.to_vec();
    all.extend_from_slice(flags);
    all
}

pub fn json_document(stdout: &str) -> Value {
    assert!(stdout.trim_end().ends_with('}'));
    serde_json::from_str(stdout).unwrap()
}

pub fn lines(stdout: &str) -> Vec<String> {
    specmap_test_utilities::lines(stdout)
}

pub fn sorted(mut values: Vec<String>) -> Vec<String> {
    values.sort();
    values
}

pub fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| value.to_string()).collect()
}

pub struct StateSnapshot {
    sandbox_state: PathBuf,
    copy: PathBuf,
    _dir: tempfile::TempDir,
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

impl StateSnapshot {
    pub fn take(sandbox: &Sandbox) -> Self {
        let dir = tempfile::Builder::new()
            .prefix("specmap-state-")
            .tempdir()
            .unwrap();
        let copy = dir.path().join(STATE);
        let sandbox_state = sandbox.root.join(STATE);
        copy_dir(&sandbox_state, &copy);
        Self {
            sandbox_state,
            copy,
            _dir: dir,
        }
    }

    pub fn restore(&self) {
        let _ = fs::remove_dir_all(&self.sandbox_state);
        copy_dir(&self.copy, &self.sandbox_state);
    }
}

pub fn no_failures() -> Vec<String> {
    Vec::new()
}

#[allow(unused_imports)]
pub use specmap_test_utilities::oracle::{failures_of, golden_failures, selected_specs};
