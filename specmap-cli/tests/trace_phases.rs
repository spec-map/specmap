mod support_e4;

use serde_json::json;
use support_e4::{recorded_names, sandbox, selected};

const FAILING_SPEC: &str = "spec/lib/failing_spec.rb";

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn files_opened_through_a_path_like_object_record_no_dependency_named_after_the_object() {
    let sandbox = sandbox();
    let names = recorded_names(&sandbox);
    assert!(names.iter().all(|name| !name.starts_with("#<")));
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_template_that_is_not_a_file_records_no_dependency_named_after_it() {
    let sandbox = sandbox();
    let names = recorded_names(&sandbox);
    assert!(names.iter().all(|name| !name.ends_with(" template")));
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_rendered_template_file_is_still_a_dependency_of_the_mailer_spec() {
    let sandbox = sandbox();
    let map = sandbox.test_map();
    assert!(
        map.specs["spec/mailers/welcome_mailer_spec.rb"]
            .contains(&"app/views/welcome_mailer/welcome.html.erb".to_string())
    );
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn work_done_after_the_last_example_does_not_record_a_failing_spec_file_as_a_root_file() {
    let sandbox = sandbox();
    sandbox.write(
        FAILING_SPEC,
        "RSpec.describe \"failing\" do\n  it { expect(1).to eq(2) }\nend\n",
    );
    sandbox.cli(&["map"]);
    let map = sandbox.test_map();
    assert!(map.failed.contains(&FAILING_SPEC.to_string()));
    assert!(!map.root.contains(&FAILING_SPEC.to_string()));
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_before_all_hook_registered_for_every_group_credits_its_reads_to_every_spec_not_to_boot_files()
{
    let sandbox = sandbox();
    let settings = "config/group_settings.txt";
    sandbox.write(settings, "strict\n");
    sandbox.write(
        "spec/lib/group_settings_spec.rb",
        "RSpec.configure do |config|\n  config.before(:all) { File.read(Rails.root.join(\"config/group_settings.txt\")) }\nend\nRSpec.describe \"group settings\" do\n  it { expect(1).to eq(1) }\nend\n",
    );
    let mapped = sandbox.cli(&["map"]);
    assert_eq!(mapped.exit_code, 0);
    let map = sandbox.test_map();
    assert!(!map.root.contains(&settings.to_string()));
    let without: Vec<&String> = map
        .specs
        .iter()
        .filter(|(_, files)| !files.contains(&settings.to_string()))
        .map(|(name, _)| name)
        .collect();
    assert!(without.is_empty());
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_change_to_a_file_a_before_all_hook_reads_selects_without_a_full_run_and_skips_nothing() {
    let sandbox = sandbox();
    let settings = "config/group_settings.txt";
    sandbox.write(settings, "strict\n");
    sandbox.write(
        "spec/lib/group_settings_spec.rb",
        "RSpec.configure do |config|\n  config.before(:all) { File.read(Rails.root.join(\"config/group_settings.txt\")) }\nend\nRSpec.describe \"group settings\" do\n  it { expect(1).to eq(1) }\nend\n",
    );
    sandbox.cli(&["map"]);
    sandbox.write(settings, "lenient\n");
    let selection = sandbox.selection();
    assert_eq!(selection["full"], json!(false));
    assert_eq!(selection["skipped"], json!([]));
}

fn late_suite_sandbox() -> (specmap_test_utilities::Sandbox, &'static str) {
    let sandbox = sandbox();
    let seed = "lib/late_suite_seed.rb";
    sandbox.write(
        seed,
        "module LateSuiteSeed\n  def self.run\n    1 + 1\n  end\nend\n",
    );
    sandbox.write(
        "spec/lib/late_suite_seed_spec.rb",
        "RSpec.configure { |config| config.before(:suite) { LateSuiteSeed.run } }\nRSpec.describe \"late suite seed\" do\n  it { expect(1).to eq(1) }\nend\n",
    );
    let mapped = sandbox.cli(&["map"]);
    assert_eq!(mapped.exit_code, 0);
    (sandbox, seed)
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_before_suite_hook_registered_after_the_tracer_records_the_files_it_runs_as_boot_files() {
    let (sandbox, seed) = late_suite_sandbox();
    let map = sandbox.test_map();
    assert!(map.root.contains(&seed.to_string()));
    assert!(
        !map.root
            .contains(&"spec/lib/late_suite_seed_spec.rb".to_string())
    );
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_change_to_a_file_a_before_suite_hook_runs_selects_everything() {
    let (sandbox, seed) = late_suite_sandbox();
    support_e4::append_change(&sandbox, seed);
    let selection = sandbox.selection();
    assert_eq!(selection["full"], json!(true));
    assert_eq!(
        selection["fullReason"],
        json!(format!("boot file changed: {seed}"))
    );
}

fn broken_teardown_sandbox() -> (specmap_test_utilities::Sandbox, &'static str) {
    let sandbox = sandbox();
    let spec = "spec/lib/broken_teardown_spec.rb";
    sandbox.write(
        spec,
        "RSpec.describe \"broken teardown\" do\n  after(:context) { raise \"teardown failed\" }\n  it { expect(1).to eq(1) }\nend\n",
    );
    (sandbox, spec)
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_spec_whose_after_context_hook_raised_is_recorded_as_failing() {
    let (sandbox, spec) = broken_teardown_sandbox();
    let mapped = sandbox.cli(&["map"]);
    assert_eq!(mapped.exit_code, 1);
    assert_eq!(sandbox.test_map().failed, [spec]);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_spec_whose_after_context_hook_raised_is_selected_by_the_next_run() {
    let (sandbox, spec) = broken_teardown_sandbox();
    sandbox.cli(&["map"]);
    let selection = sandbox.selection();
    assert!(
        selection["selected"][spec]
            .as_array()
            .unwrap()
            .contains(&json!({ "kind": "previously-failed" }))
    );
}

fn status_file_sandbox() -> specmap_test_utilities::Sandbox {
    let sandbox = sandbox();
    let status_file = "spec/examples.txt";
    sandbox.write(
        "spec/spec_helper.rb",
        &format!(
            "{}RSpec.configure {{ |config| config.example_status_persistence_file_path = \"{status_file}\" }}\n",
            sandbox.read("spec/spec_helper.rb")
        ),
    );
    sandbox.write(
        ".gitignore",
        &format!("{}{status_file}\n", sandbox.read(".gitignore")),
    );
    let mapped = sandbox.cli(&["map"]);
    assert_eq!(mapped.exit_code, 0);
    sandbox
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn rspecs_example_status_file_is_not_recorded() {
    let sandbox = status_file_sandbox();
    let status_file = "spec/examples.txt".to_string();
    let map = sandbox.test_map();
    assert!(sandbox.read_if_present(&status_file).is_some());
    assert!(!map.root.contains(&status_file));
    assert!(!map.inventory.contains_key(&status_file));
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_run_that_rewrites_rspecs_example_status_file_does_not_make_the_next_one_a_full_run() {
    let sandbox = status_file_sandbox();
    let ran = sandbox.cli(&["run"]);
    assert_eq!(ran.exit_code, 0);
    assert_eq!(sandbox.selection()["full"], json!(false));
}

fn shared_helper_sandbox() -> (
    specmap_test_utilities::Sandbox,
    [&'static str; 2],
    [&'static str; 2],
) {
    let sandbox = sandbox();
    let helper = "spec/shared_settings/wait_time.rb";
    let loaded = "spec/shared_settings/wait_time_default.rb";
    let specs = [
        "spec/lib/wait_time_first_spec.rb",
        "spec/lib/wait_time_second_spec.rb",
    ];
    sandbox.write(loaded, "WAIT_TIME_DEFAULT = 5\n");
    sandbox.write(
        helper,
        "require_relative \"wait_time_default\"\n$wait_time = WAIT_TIME_DEFAULT\n",
    );
    sandbox.write(
        specs[0],
        &format!("require \"shared_settings/wait_time\"\nRSpec.describe \"wait time in {}\" do\n  it {{ expect($wait_time).to eq(5) }}\nend\n", specs[0]),
    );
    sandbox.write(
        specs[1],
        &format!("require \"shared_settings/wait_time\"\nRSpec.describe \"wait time in {}\" do\n  it {{ expect($wait_time).to eq(5) }}\nend\n", specs[1]),
    );
    let mapped = sandbox.cli(&["map"]);
    assert_eq!(mapped.exit_code, 0);
    (sandbox, [helper, loaded], specs)
}

fn selection_after_changing(
    sandbox: &specmap_test_utilities::Sandbox,
    file: &str,
) -> serde_json::Value {
    sandbox.with(
        &[file],
        || support_e4::append_change(sandbox, file),
        || sandbox.selection(),
    )
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_helper_several_spec_files_require_is_a_dependency_of_each_of_them() {
    let (sandbox, [helper, _], specs) = shared_helper_sandbox();
    let selection = selection_after_changing(&sandbox, helper);
    assert_eq!(selection["full"], json!(false));
    let chosen = selected(&selection);
    assert!(specs.iter().all(|spec| chosen.contains(&spec.to_string())));
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_file_a_shared_helper_requires_is_a_dependency_of_every_spec_that_requires_the_helper() {
    let (sandbox, [_, loaded], specs) = shared_helper_sandbox();
    let selection = selection_after_changing(&sandbox, loaded);
    assert_eq!(selection["full"], json!(false));
    let chosen = selected(&selection);
    assert!(specs.iter().all(|spec| chosen.contains(&spec.to_string())));
}
