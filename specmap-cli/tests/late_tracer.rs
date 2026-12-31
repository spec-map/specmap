mod support_e4;

use support_e4::{SHELF_ITEM, append_change, assert_fails_and_keeps_map, replace_line, sandbox};

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_tracer_that_starts_after_the_app_booted_makes_map_and_run_fail_loudly_and_keep_the_map() {
    let sandbox = sandbox();
    let config = sandbox.read(".specmap/specmap.yml");
    sandbox.write(
        ".specmap/specmap.yml",
        &replace_line(
            &config,
            "test_command: ",
            "test_command: [\"env\", \"-u\", \"RUBYOPT\", \"bundle\", \"exec\", \"rspec\"]",
        ),
    );
    sandbox.with(
        &[SHELF_ITEM],
        || append_change(&sandbox, SHELF_ITEM),
        || {
            assert_fails_and_keeps_map(
                &sandbox,
                &["the app had already booted when the tracer started: RUBYOPT did not reach the test process"],
            )
        },
    );
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_tracer_does_not_trip_when_rubyopt_reaches_rspec() {
    let sandbox = sandbox();
    let result = sandbox.cli(&["map"]);
    assert_eq!(result.exit_code, 0);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_run_rspec_stopped_early_makes_map_and_run_fail_loudly_and_keep_the_map() {
    let sandbox = sandbox();
    sandbox.write(
        ".rspec",
        &format!("{}--fail-fast\n", sandbox.read(".rspec")),
    );
    sandbox.write(
        "spec/aaa_broken_spec.rb",
        "RSpec.describe 'broken' do\n  it { expect(1).to eq(2) }\nend\n",
    );
    assert_fails_and_keeps_map(&sandbox, &["RSpec stopped before running every spec"]);
}

fn focus_sandbox() -> specmap_test_utilities::Sandbox {
    let sandbox = sandbox();
    sandbox.write(
        "spec/spec_helper.rb",
        &format!(
            "{}RSpec.configure {{ |c| c.filter_run_when_matching :focus }}\n",
            sandbox.read("spec/spec_helper.rb")
        ),
    );
    sandbox
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_run_limited_by_an_rspec_inclusion_filter_fails_loudly_naming_the_filter_and_keeps_the_map() {
    let sandbox = sandbox();
    let spec = sandbox.read("spec/lib/feature_flags_spec.rb");
    sandbox.write(
        "spec/spec_helper.rb",
        &format!(
            "{}RSpec.configure {{ |c| c.filter_run_when_matching :focus }}\n",
            sandbox.read("spec/spec_helper.rb")
        ),
    );
    sandbox.write(
        "spec/lib/feature_flags_spec.rb",
        &spec.replacen("  it \"", "  fit \"", 1),
    );
    assert_fails_and_keeps_map(&sandbox, &["RSpec ran only the examples matching", "focus"]);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn the_focus_setting_alone_with_nothing_focused_does_not_trip() {
    let sandbox = focus_sandbox();
    let result = sandbox.cli(&["map"]);
    assert_eq!(result.exit_code, 0);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_run_in_rspecs_own_dry_run_mode_makes_map_and_run_fail_loudly_and_keep_the_map() {
    let sandbox = sandbox();
    sandbox.write(".rspec", &format!("{}--dry-run\n", sandbox.read(".rspec")));
    assert_fails_and_keeps_map(&sandbox, &["RSpec ran in its own dry-run mode"]);
}

fn nested_rspec_sandbox() -> specmap_test_utilities::Sandbox {
    let sandbox = sandbox();
    sandbox.write(
        "spec/lib/nested_inner.rb",
        "RSpec.describe \"inner\" do\n  it(\"first\") { expect(1).to eq(1) }\n  it(\"second\") { expect(1).to eq(1) }\nend\n",
    );
    sandbox.write(
        "spec/lib/nested_rspec_spec.rb",
        "RSpec.describe \"nested rspec\" do\n  it \"runs one example by line number\" do\n    expect(system(\"bundle exec rspec spec/lib/nested_inner.rb:2 > /dev/null 2>&1\")).to be(true)\n  end\n\n  it \"runs a dry run\" do\n    expect(system(\"bundle exec rspec --dry-run spec/lib/nested_inner.rb > /dev/null 2>&1\")).to be(true)\n  end\nend\n",
    );
    sandbox
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_spec_that_runs_its_own_rspec_process_does_not_fail_the_outer_map() {
    let sandbox = nested_rspec_sandbox();
    let mapped = sandbox.cli(&["map"]);
    assert_eq!(mapped.exit_code, 0);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_spec_that_runs_its_own_rspec_process_leaves_no_failing_spec_in_the_map() {
    let sandbox = nested_rspec_sandbox();
    sandbox.cli(&["map"]);
    assert!(sandbox.test_map().failed.is_empty());
}
