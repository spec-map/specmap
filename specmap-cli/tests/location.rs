mod support_e3;

use specmap_engine::rspec::tracer_env;
use specmap_test_utilities::{
    Sandbox, SandboxOptions, copied_from_example, copy_example, tracer_load_paths,
};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{LazyLock, Mutex};
use support_e3::*;
use tempfile::TempDir;

const SHELF_ITEM: &str = "app/models/shelf_item.rb";
const LEFT_OUT_FOLDERS: [&str; 7] = [
    "tmp",
    "log",
    "vendor",
    "bundle",
    "coverage",
    "node_modules",
    ".specmap",
];

struct Pair {
    ordinary: Sandbox,
    unusual: Sandbox,
    _base: TempDir,
}

static PAIR: LazyLock<Mutex<Pair>> = LazyLock::new(|| {
    let base = tempfile::Builder::new()
        .prefix("specmap-location-")
        .tempdir()
        .unwrap();
    let mut parent = base.path().to_path_buf();
    parent.extend(LEFT_OUT_FOLDERS);
    let ordinary = Sandbox::create(SandboxOptions::default());
    let unusual = Sandbox::create(SandboxOptions {
        parent: Some(parent),
        ..SandboxOptions::default()
    });
    Mutex::new(Pair {
        ordinary,
        unusual,
        _base: base,
    })
});

fn pair() -> std::sync::MutexGuard<'static, Pair> {
    PAIR.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn files_under(dir: &Path) -> Vec<String> {
    fn walk(base: &Path, dir: &Path, found: &mut Vec<String>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(base, &path, found);
            } else {
                found.push(
                    path.strip_prefix(base)
                        .unwrap()
                        .to_string_lossy()
                        .into_owned(),
                );
            }
        }
    }
    let mut found = Vec::new();
    walk(dir, dir, &mut found);
    found.sort();
    found
}

fn touch(path: &Path) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, "").unwrap();
}

fn copy_of_example_checked_out_at(checkout: &[&str]) -> Vec<String> {
    let base = tempfile::tempdir().unwrap();
    let mut example: PathBuf = base.path().to_path_buf();
    example.extend(checkout);
    example.push("examples/rails_app");
    for file in [
        SHELF_ITEM,
        "spec/log/parser_spec.rb",
        "log/test.log",
        "tmp/cache/x",
    ] {
        touch(&example.join(file));
    }
    let copy = base.path().join("copy");
    copy_example(&example, &copy).unwrap();
    files_under(&copy)
}

#[test]
fn fr14_the_sandbox_copy_leaves_out_log_tmp_vendor_bundle_and_specmap_but_its_config() {
    assert!(!copied_from_example("log"));
    assert!(!copied_from_example("log/test.log"));
    assert!(!copied_from_example("tmp"));
    assert!(!copied_from_example("tmp/cache/x"));
    assert!(!copied_from_example(".specmap/map/meta.json"));
    assert!(!copied_from_example("vendor/bundle/ruby/4.0.0/gems"));
    assert!(copied_from_example(".specmap"));
    assert!(copied_from_example(".specmap/specmap.yml"));
}

#[test]
fn fr14_the_sandbox_copy_keeps_files_and_folders_that_only_share_those_names() {
    assert!(copied_from_example(""));
    assert!(copied_from_example("app/models/shelf_item.rb"));
    assert!(copied_from_example("spec/log/parser_spec.rb"));
    assert!(copied_from_example("lib/tmp/cleaner.rb"));
    assert!(copied_from_example("config/tmp.yml"));
    assert!(copied_from_example("logs/x"));
    assert!(copied_from_example("vendor/assets/app.js"));
}

#[test]
fn fr14_the_sandbox_copy_is_the_same_for_an_ordinary_checkout() {
    assert_eq!(
        copy_of_example_checked_out_at(&["repo"]),
        vec![SHELF_ITEM, "spec/log/parser_spec.rb"]
    );
}

#[test]
fn fr14_the_sandbox_copy_is_the_same_for_a_checkout_under_left_out_folders() {
    let mut checkout = LEFT_OUT_FOLDERS.to_vec();
    checkout.push("repo");
    assert_eq!(
        copy_of_example_checked_out_at(&checkout),
        vec![SHELF_ITEM, "spec/log/parser_spec.rb"]
    );
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr14_a_project_under_left_out_folders_records_the_same_map_as_an_ordinary_location() {
    let pair = pair();
    let expected = pair.ordinary.test_map();
    let actual = pair.unusual.test_map();
    let root = pair.unusual.root.to_string_lossy().into_owned();
    let expected_files: Vec<&String> = expected.inventory.keys().collect();
    let actual_files: Vec<&String> = actual.inventory.keys().collect();
    assert!(root.contains("/tmp/log/vendor/bundle/coverage/node_modules/.specmap/"));
    assert!(!actual.specs.is_empty());
    assert_eq!(actual.specs, expected.specs);
    assert_eq!(actual.root, expected.root);
    assert_eq!(actual.indirect_dependencies, expected.indirect_dependencies);
    assert_eq!(actual_files, expected_files);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr14_a_project_under_left_out_folders_selects_the_same_specs_for_the_same_change() {
    let pair = pair();
    let change = |sandbox: &Sandbox| {
        sandbox.with(
            &[SHELF_ITEM],
            || append_change(sandbox, SHELF_ITEM),
            || sandbox.selection(),
        )
    };
    let expected = change(&pair.ordinary);
    let actual = change(&pair.unusual);
    assert_eq!(actual["changedFiles"], serde_json::json!([SHELF_ITEM]));
    assert_eq!(actual["full"], false);
    assert_eq!(actual["selected"], expected["selected"]);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr14_a_gem_installed_under_a_path_with_a_space_loads_the_tracer_into_ruby() {
    let base = tempfile::tempdir().unwrap();
    let installed = base.path().join("Jane Doe/gems");
    let folders: Vec<String> = tracer_load_paths()
        .split(':')
        .enumerate()
        .map(|(index, folder)| {
            let target = installed.join(index.to_string());
            copy_example(Path::new(folder), &target).unwrap();
            target.to_string_lossy().into_owned()
        })
        .collect();
    let env: BTreeMap<String, String> = std::env::vars().collect();
    let tracer = tracer_env(&folders.join(":"), &env);
    let output = Command::new("ruby")
        .args(["-e", "print defined?(SpecmapTracer)"])
        .current_dir(base.path())
        .env("RUBYLIB", tracer.ruby_lib)
        .env("RUBYOPT", tracer.ruby_opt)
        .env("SPECMAP_ROOT", base.path())
        .env("SPECMAP_TRACE_DIR", base.path().join("traces"))
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "constant");
}
