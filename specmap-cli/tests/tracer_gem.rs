mod support_e4;

use serde_json::Value;
use specmap_test_utilities::{Sandbox, copy_example, tracer_load_paths};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use support_e4::{SHELF_ITEM, META, append_change, sandbox};
use tempfile::TempDir;

const GEM_LINE_PREFIX: &str = "  gem \"specmap\", git:";
const BROKEN_SOURCE: &str = "this is not C\n";

fn gem_root() -> PathBuf {
    let lib = tracer_load_paths().split(':').next().unwrap().to_string();
    Path::new(&lib).parent().unwrap().to_path_buf()
}

fn gem_copy(patch: impl FnOnce(&Path)) -> TempDir {
    let copy = tempfile::tempdir().unwrap();
    copy_example(&gem_root(), copy.path()).unwrap();
    for entry in fs::read_dir(copy.path().join("lib")).unwrap() {
        let path = entry.unwrap().path();
        if path
            .file_name()
            .is_some_and(|name| name.to_string_lossy().starts_with("specmap_native."))
        {
            fs::remove_file(path).unwrap();
        }
    }
    patch(copy.path());
    copy
}

fn use_gem_from(sandbox: &Sandbox, path: &Path) {
    let gemfile = sandbox.read("Gemfile");
    let replaced: Vec<String> = gemfile
        .lines()
        .map(|line| {
            if line.starts_with(GEM_LINE_PREFIX) {
                format!("  gem \"specmap\", path: \"{}\"", path.display())
            } else {
                line.to_string()
            }
        })
        .collect();
    sandbox.write("Gemfile", &format!("{}\n", replaced.join("\n")));
    let status = Command::new("bundle")
        .args(["install", "--local"])
        .current_dir(&sandbox.root)
        .env_remove("RUBYOPT")
        .status()
        .unwrap();
    assert!(status.success());
}

fn without_the_gem(sandbox: &Sandbox) {
    let gemfile = sandbox.read("Gemfile");
    let kept: Vec<&str> = gemfile
        .lines()
        .filter(|line| !line.starts_with(GEM_LINE_PREFIX))
        .collect();
    sandbox.write("Gemfile", &format!("{}\n", kept.join("\n")));
}

fn sandbox_without_the_gem() -> Sandbox {
    let sandbox = sandbox();
    without_the_gem(&sandbox);
    sandbox
}

fn sandbox_with_another_payload_version() -> (Sandbox, TempDir) {
    let sandbox = sandbox();
    let copy = gem_copy(|root| {
        let version = root.join("lib/specmap/version.rb");
        let text = fs::read_to_string(&version).unwrap();
        fs::write(
            &version,
            text.replace("PAYLOAD_VERSION = 1", "PAYLOAD_VERSION = 999"),
        )
        .unwrap();
    });
    use_gem_from(&sandbox, copy.path());
    (sandbox, copy)
}

fn sandbox_whose_extension_did_not_build() -> (Sandbox, TempDir) {
    let sandbox = sandbox();
    let copy = gem_copy(|root| {
        fs::write(
            root.join("ext/specmap_native/specmap_native.c"),
            BROKEN_SOURCE,
        )
        .unwrap();
    });
    use_gem_from(&sandbox, copy.path());
    (sandbox, copy)
}

fn with_a_change(sandbox: Sandbox) -> Sandbox {
    append_change(&sandbox, SHELF_ITEM);
    sandbox
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr1_map_without_the_gem_fails_and_names_the_reason() {
    let result = sandbox_without_the_gem().cli(&["map"]);
    assert!(
        result
            .stderr
            .contains("the tracer is not available: the gem could not be loaded")
    );
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr1_map_without_the_gem_says_what_ruby_printed() {
    let result = sandbox_without_the_gem().cli(&["map"]);
    assert!(
        result
            .stderr
            .contains("cannot load such file -- specmap/probe")
    );
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr1_map_without_the_gem_tells_how_to_add_it() {
    let result = sandbox_without_the_gem().cli(&["map"]);
    assert!(
        result
            .stderr
            .contains("add `gem \"specmap\"` to the test group of the project's Gemfile")
    );
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr1_map_without_the_gem_exits_with_one() {
    assert_eq!(sandbox_without_the_gem().cli(&["map"]).exit_code, 1);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr1_map_without_the_gem_keeps_the_map() {
    let sandbox = sandbox_without_the_gem();
    let meta = sandbox.read(META);
    sandbox.cli(&["map"]);
    assert_eq!(sandbox.read(META), meta);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr3_run_without_the_gem_says_it_runs_every_spec_untraced() {
    let sandbox = with_a_change(sandbox_without_the_gem());
    let result = sandbox.cli(&["run", "--json"]);
    assert!(
        result
            .stderr
            .contains("Full run: the tracer is not available")
    );
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr3_run_without_the_gem_runs_every_spec() {
    let sandbox = with_a_change(sandbox_without_the_gem());
    let report: Value = sandbox.cli(&["run", "--json"]).json();
    assert_eq!(report["ran"].as_array().unwrap().len(), report["total"]);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr3_run_without_the_gem_reports_a_full_run() {
    let sandbox = with_a_change(sandbox_without_the_gem());
    let report: Value = sandbox.cli(&["run", "--json"]).json();
    assert_eq!(report["full"], true);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr3_run_without_the_gem_keeps_the_map() {
    let sandbox = with_a_change(sandbox_without_the_gem());
    let meta = sandbox.read(META);
    sandbox.cli(&["run"]);
    assert_eq!(sandbox.read(META), meta);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr1_map_with_a_gem_of_another_payload_version_names_both_versions() {
    let (sandbox, _copy) = sandbox_with_another_payload_version();
    let result = sandbox.cli(&["map"]);
    assert!(
        result
            .stderr
            .contains("writes trace payload version 999, and this specmap reads version 1")
    );
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr1_map_with_a_gem_of_another_payload_version_keeps_the_map() {
    let (sandbox, _copy) = sandbox_with_another_payload_version();
    let meta = sandbox.read(META);
    sandbox.cli(&["map"]);
    assert_eq!(sandbox.read(META), meta);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr3_run_with_a_gem_of_another_payload_version_runs_every_spec_untraced() {
    let (sandbox, _copy) = sandbox_with_another_payload_version();
    append_change(&sandbox, SHELF_ITEM);
    let report: Value = sandbox.cli(&["run", "--json"]).json();
    assert_eq!(report["full"], true);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr1_map_whose_extension_did_not_build_says_the_extension_did_not_load() {
    let (sandbox, _copy) = sandbox_whose_extension_did_not_build();
    let result = sandbox.cli(&["map"]);
    assert!(result.stderr.contains(
        "the gem's native extension did not load (cannot load such file -- specmap_native)"
    ));
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr1_map_whose_extension_did_not_build_keeps_the_map() {
    let (sandbox, _copy) = sandbox_whose_extension_did_not_build();
    let meta = sandbox.read(META);
    sandbox.cli(&["map"]);
    assert_eq!(sandbox.read(META), meta);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr3_run_whose_extension_did_not_build_runs_every_spec_untraced() {
    let (sandbox, _copy) = sandbox_whose_extension_did_not_build();
    append_change(&sandbox, SHELF_ITEM);
    let report: Value = sandbox.cli(&["run", "--json"]).json();
    assert_eq!(report["full"], true);
}

fn with_test_command(sandbox: &Sandbox, command: &str) {
    let config = sandbox.read(".specmap/specmap.yml");
    let replaced: Vec<String> = config
        .lines()
        .map(|line| {
            if line.starts_with("test_command:") {
                format!("test_command: {command}")
            } else {
                line.to_string()
            }
        })
        .collect();
    sandbox.write(
        ".specmap/specmap.yml",
        &format!("{}\n", replaced.join("\n")),
    );
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr1_map_names_a_test_command_that_cannot_be_started() {
    let sandbox = sandbox();
    with_test_command(&sandbox, "[\"specmap-missing-command-4815\", \"rspec\"]");
    let result = sandbox.cli(&["map"]);
    assert!(
        result
            .stderr
            .contains("could not start the test command \"specmap-missing-command-4815\": ")
    );
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr1_a_second_map_reuses_the_probed_gem_instead_of_booting_bundler_again() {
    let result = sandbox().cli(&["map", "--debug"]);
    assert!(result.stderr.contains("from the probe cache"));
}
