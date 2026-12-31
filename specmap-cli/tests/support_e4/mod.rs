#![allow(dead_code)]

use serde_json::Value;
use specmap_test_utilities::{CliResult, Sandbox, SandboxOptions, tracer_load_paths};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::Command;
use tempfile::TempDir;

pub const META: &str = ".specmap/map/meta.json";
pub const SHELF_ITEM: &str = "app/models/shelf_item.rb";

pub fn temp_root(prefix: &str) -> TempDir {
    tempfile::Builder::new().prefix(prefix).tempdir().unwrap()
}

pub fn write_file(root: &Path, file: &str, content: &str) {
    let path = root.join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, content).unwrap();
}

pub struct Traced {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
    pub payload: Value,
}

pub fn trace_script(root: &Path, script: &str) -> Traced {
    write_file(root, "script.rb", script);
    let traces = root.join("traces");
    let output = Command::new("ruby")
        .arg("-r")
        .arg("specmap/tracer")
        .arg("script.rb")
        .current_dir(root)
        .env("RUBYLIB", tracer_load_paths())
        .env("SPECMAP_ROOT", root)
        .env("SPECMAP_TRACE_DIR", &traces)
        .output()
        .unwrap();
    let payload = fs::read_dir(&traces)
        .ok()
        .and_then(|mut entries| entries.next())
        .map(|entry| fs::read_to_string(entry.unwrap().path()).unwrap())
        .map(|text| serde_json::from_str(&text).unwrap())
        .unwrap_or(Value::Null);
    Traced {
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        exit_code: output.status.code().unwrap_or(1),
        payload,
    }
}

pub fn trace_files(root: &Path, files: &[(&str, &str)], script: &str) -> Traced {
    for (file, source) in files {
        write_file(root, file, source);
    }
    trace_script(root, script)
}

pub fn strings(value: &Value) -> Vec<String> {
    value
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item.as_str().unwrap().to_string())
        .collect()
}

pub fn assert_contains_all(value: &Value, expected: &[&str]) {
    let actual = strings(value);
    for item in expected {
        assert!(
            actual.iter().any(|entry| entry == item),
            "{item} missing from {actual:?}"
        );
    }
}

pub fn assert_contains_none(value: &Value, unexpected: &[&str]) {
    let actual = strings(value);
    for item in unexpected {
        assert!(
            !actual.iter().any(|entry| entry == item),
            "{item} found in {actual:?}"
        );
    }
}

pub fn sandbox() -> Sandbox {
    Sandbox::create(SandboxOptions::default())
}

pub fn replace_line(text: &str, prefix: &str, replacement: &str) -> String {
    let replaced = text
        .lines()
        .map(|line| {
            if line.starts_with(prefix) {
                replacement
            } else {
                line
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    format!("{replaced}\n")
}

pub fn selected(selection: &Value) -> Vec<String> {
    selection["selected"]
        .as_object()
        .unwrap()
        .keys()
        .cloned()
        .collect()
}

pub fn append_change(sandbox: &Sandbox, file: &str) {
    sandbox.write(file, &format!("{}\n# change\n", sandbox.read(file)));
}

pub fn assert_fails_and_keeps_map(sandbox: &Sandbox, expected: &[&str]) {
    let meta = sandbox.read(META);
    for command in ["map", "run"] {
        let result: CliResult = sandbox.cli(&[command]);
        assert_eq!(result.exit_code, 1, "{command}");
        for fragment in expected {
            assert!(
                result.stderr.contains(fragment),
                "{command}: {fragment} not in {}",
                result.stderr
            );
        }
        assert_eq!(sandbox.read(META), meta);
    }
}

pub fn recorded_names(sandbox: &Sandbox) -> Vec<String> {
    let map = sandbox.test_map();
    map.root
        .iter()
        .cloned()
        .chain(map.specs.values().flatten().cloned())
        .collect::<BTreeSet<String>>()
        .into_iter()
        .collect()
}
