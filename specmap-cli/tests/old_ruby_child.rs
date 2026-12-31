mod support_e4;

use specmap_core::ruby_version::is_supported_ruby;
use specmap_engine::rspec::tracer_env;
use specmap_test_utilities::tracer_load_paths;
use std::collections::BTreeMap;
use std::fs;
use std::process::Command;
use support_e4::temp_root;

const OLDER_RUBY: &str = "/usr/bin/ruby";

fn older_ruby_version() -> Option<String> {
    let output = Command::new(OLDER_RUBY)
        .args(["-e", "print RUBY_VERSION"])
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn run_untraced_child() -> Option<(std::process::Output, Vec<String>)> {
    older_ruby_version().filter(|version| !is_supported_ruby(version))?;
    let work = temp_root("specmap-old-ruby-");
    let env = tracer_env(tracer_load_paths(), &BTreeMap::new());
    let output = Command::new(OLDER_RUBY)
        .args(["-e", "print \"child ok\""])
        .env("RUBYLIB", env.ruby_lib)
        .env("RUBYOPT", env.ruby_opt)
        .env("SPECMAP_ROOT", work.path())
        .env("SPECMAP_TRACE_DIR", work.path().join("traces"))
        .output()
        .unwrap();
    let left_behind = fs::read_dir(work.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    Some((output, left_behind))
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_child_on_a_ruby_the_tracer_does_not_support_runs_untraced() {
    run_untraced_child().iter().for_each(|(output, _)| {
        assert!(output.status.success());
        assert_eq!(String::from_utf8_lossy(&output.stdout), "child ok");
    });
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_child_on_a_ruby_the_tracer_does_not_support_writes_no_trace() {
    run_untraced_child()
        .iter()
        .for_each(|(_, left_behind)| assert!(left_behind.is_empty()));
}
