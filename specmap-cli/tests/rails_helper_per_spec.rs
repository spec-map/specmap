mod support_e4;

use serde_json::json;
use specmap_test_utilities::Sandbox;
use std::fs;
use std::path::{Path, PathBuf};
use support_e4::{SHELF_ITEM, append_change, sandbox, selected};

const INITIALIZER: &str = "config/initializers/sidekiq.rb";
const BOOT_FILES: [&str; 8] = [
    INITIALIZER,
    "config/application.rb",
    "config/environment.rb",
    "config/environments/test.rb",
    "spec/factories/shelves.rb",
    "spec/rails_helper.rb",
    "spec/spec_helper.rb",
    "spec/support/helpers/session.rb",
];
const SHELF_ITEM_DEPENDENTS: [&str; 4] = [
    "spec/models/shelf_spec.rb",
    "spec/services/shelves/add_item_spec.rb",
    "spec/requests/api/shelf_items_spec.rb",
    "spec/preloaders/shelves/items_preloader_spec.rb",
];
const UNRELATED: [&str; 1] = ["spec/lib/csv_exporter_spec.rb"];

fn collect_specs(root: &Path, dir: &Path, found: &mut Vec<String>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path: PathBuf = entry.unwrap().path();
        if path.is_dir() {
            collect_specs(root, &path, found);
        } else if path.to_string_lossy().ends_with("_spec.rb") {
            found.push(
                path.strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .into_owned(),
            );
        }
    }
}

fn spec_files(sandbox: &Sandbox) -> Vec<String> {
    let mut found = vec![];
    collect_specs(&sandbox.root, &sandbox.root.join("spec"), &mut found);
    found.sort();
    found
}

fn require_in_every_spec(sandbox: &Sandbox, line_for: impl Fn(&str) -> String) -> Vec<String> {
    sandbox.write(".rspec", "--require spec_helper\n--format progress\n");
    let specs = spec_files(sandbox);
    for spec in &specs {
        sandbox.write(spec, &format!("{}\n{}", line_for(spec), sandbox.read(spec)));
    }
    specs
}

fn require_sandbox() -> (Sandbox, Vec<String>) {
    let sandbox = sandbox();
    let specs = require_in_every_spec(&sandbox, |_| "require \"rails_helper\"".to_string());
    sandbox.record();
    (sandbox, specs)
}

fn require_relative_sandbox() -> (Sandbox, Vec<String>) {
    let sandbox = sandbox();
    let specs = require_in_every_spec(&sandbox, |spec| {
        let depth = spec.matches('/').count();
        format!(
            "require_relative \"{}spec/rails_helper\"",
            "../".repeat(depth)
        )
    });
    (sandbox, specs)
}

fn assert_boot_files_recorded(sandbox: &Sandbox, specs: &[String]) {
    let root = sandbox.test_map().root;
    assert!(
        BOOT_FILES
            .iter()
            .all(|file| root.contains(&file.to_string()))
    );
    assert!(specs.iter().all(|spec| !root.contains(spec)));
}

fn initializer_selection(sandbox: &Sandbox) -> serde_json::Value {
    sandbox.with(
        &[INITIALIZER],
        || append_change(sandbox, INITIALIZER),
        || sandbox.selection(),
    )
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_project_whose_specs_each_require_rails_helper_records_what_the_app_boots_as_boot_files() {
    let (sandbox, specs) = require_sandbox();
    assert_boot_files_recorded(&sandbox, &specs);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_project_whose_specs_each_require_rails_helper_does_not_record_a_model_as_a_boot_file() {
    let (sandbox, _) = require_sandbox();
    assert!(!sandbox.test_map().root.contains(&SHELF_ITEM.to_string()));
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_project_whose_specs_each_require_rails_helper_selects_everything_when_an_initializer_changes()
{
    let (sandbox, _) = require_sandbox();
    let selection = initializer_selection(&sandbox);
    assert_eq!(selection["full"], json!(true));
    assert_eq!(
        selection["fullReason"],
        json!(format!("boot file changed: {INITIALIZER}"))
    );
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_project_whose_specs_each_require_rails_helper_still_selects_the_dependents_of_a_model() {
    let (sandbox, _) = require_sandbox();
    let selection = sandbox.with(
        &[SHELF_ITEM],
        || append_change(&sandbox, SHELF_ITEM),
        || sandbox.selection(),
    );
    let chosen = selected(&selection);
    assert_eq!(selection["full"], json!(false));
    assert!(
        SHELF_ITEM_DEPENDENTS
            .iter()
            .all(|spec| chosen.contains(&spec.to_string()))
    );
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_project_whose_specs_each_require_rails_helper_skips_unrelated_specs_on_a_model_change() {
    let (sandbox, _) = require_sandbox();
    let selection = sandbox.with(
        &[SHELF_ITEM],
        || append_change(&sandbox, SHELF_ITEM),
        || sandbox.selection(),
    );
    let chosen = selected(&selection);
    assert!(
        UNRELATED
            .iter()
            .all(|spec| !chosen.contains(&spec.to_string()))
    );
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_project_whose_specs_load_rails_helper_with_require_relative_maps_with_boot_files_and_no_spec_among_them()
 {
    let (sandbox, specs) = require_relative_sandbox();
    let mapped = sandbox.cli(&["map"]);
    assert_eq!(mapped.exit_code, 0);
    assert_boot_files_recorded(&sandbox, &specs);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_project_whose_specs_load_rails_helper_with_require_relative_selects_everything_when_an_initializer_changes()
 {
    let (sandbox, _) = require_relative_sandbox();
    sandbox.cli(&["map"]);
    let selection = initializer_selection(&sandbox);
    assert_eq!(selection["full"], json!(true));
    assert_eq!(
        selection["fullReason"],
        json!(format!("boot file changed: {INITIALIZER}"))
    );
}
