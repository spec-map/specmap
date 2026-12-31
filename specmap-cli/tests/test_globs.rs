mod support_e3;

use specmap_test_utilities::{Sandbox, SandboxOptions};
use support_e3::*;

const OUTSIDE_SPEC: &str = "spec/outside_globs/always_fails_spec.rb";

fn set_test_globs(sandbox: &Sandbox, globs: &str) {
    set_config(sandbox, "test_globs", globs);
}

fn stops_when_the_globs_match_nothing(command: &[&str]) {
    let sandbox = Sandbox::create(SandboxOptions::default());
    set_test_globs(&sandbox, "[\"specs/**/*_spec.rb\"]");
    let result = sandbox.cli(command);
    let output = format!("{}{}", result.stdout, result.stderr);
    assert_eq!(result.exit_code, 1);
    assert!(
        result
            .stderr
            .contains("test_globs [\"specs/**/*_spec.rb\"] matched no spec file")
    );
    assert!(!output.contains(" examples, "));
    assert!(!output.contains(" example, "));
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn map_never_executes_a_spec_the_globs_do_not_match() {
    let sandbox = Sandbox::create(SandboxOptions::default());
    set_test_globs(&sandbox, "[\"spec/validators/**/*_spec.rb\"]");
    sandbox.write(
        OUTSIDE_SPEC,
        "RSpec.describe 'outside the globs' do\n  it { expect(1).to eq(2) }\nend\n",
    );
    sandbox.remove(".specmap/map");
    let recorded = sandbox.cli(&["map"]);
    assert_eq!(recorded.exit_code, 0);
    assert!(!sandbox.test_map().specs.is_empty());
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn run_never_executes_a_spec_the_globs_do_not_match() {
    let sandbox = Sandbox::create(SandboxOptions::default());
    set_test_globs(&sandbox, "[\"spec/validators/**/*_spec.rb\"]");
    sandbox.write(
        OUTSIDE_SPEC,
        "RSpec.describe 'outside the globs' do\n  it { expect(1).to eq(2) }\nend\n",
    );
    sandbox.remove(".specmap/map");
    let run = sandbox.cli(&["run"]);
    assert_eq!(run.exit_code, 0);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn map_stops_with_an_error_naming_test_globs_when_they_match_no_spec_file() {
    stops_when_the_globs_match_nothing(&["map"]);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn run_stops_with_an_error_naming_test_globs_when_they_match_no_spec_file() {
    stops_when_the_globs_match_nothing(&["run"]);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn plan_stops_with_an_error_naming_test_globs_when_they_match_no_spec_file() {
    stops_when_the_globs_match_nothing(&["plan"]);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_dry_run_stops_with_an_error_naming_test_globs_when_they_match_no_spec_file() {
    stops_when_the_globs_match_nothing(&["run", "--dry-run"]);
}
