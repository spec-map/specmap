mod support_e3;

use serde_json::json;
use specmap_test_utilities::{Sandbox, SandboxOptions};
use std::collections::BTreeMap;
use std::sync::{LazyLock, Mutex};
use support_e3::*;

static SANDBOX: Shared = LazyLock::new(|| {
    let ignored = BTreeMap::from([
        (OVERRIDES.to_string(), "theme: dark\n".to_string()),
        (UNUSED_IGNORED.to_string(), "unused: true\n".to_string()),
    ]);
    Mutex::new(Sandbox::create(SandboxOptions {
        ignored,
        ..SandboxOptions::default()
    }))
});

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn deleting_a_model_selects_its_dependents() {
    let sandbox = locked(&SANDBOX);
    let selection = sandbox.with(
        &["app/models/shelf_item.rb"],
        || sandbox.remove("app/models/shelf_item.rb"),
        || sandbox.selection(),
    );
    let chosen = selected(&selection);
    assert_eq!(selection["full"], false);
    assert_eq!(
        selection["changedFiles"],
        json!(["app/models/shelf_item.rb"])
    );
    assert_eq!(missing(&chosen, &SHELF_ITEM_DEPENDENTS), none());
    assert_eq!(unexpected(&chosen, &VALIDATOR_DEPENDENTS), none());
    assert_eq!(unexpected(&chosen, &UNRELATED), none());
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn deleting_a_concern_selects_every_class_that_included_it() {
    let sandbox = locked(&SANDBOX);
    let chosen = sandbox.with(
        &["app/models/concerns/publishable.rb"],
        || sandbox.remove("app/models/concerns/publishable.rb"),
        || selected_specs(&sandbox),
    );
    assert_eq!(
        missing(
            &chosen,
            &["spec/models/shelf_spec.rb", "spec/models/exhibit_spec.rb"]
        ),
        none()
    );
    assert_eq!(unexpected(&chosen, &UNRELATED), none());
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn deleting_a_spec_neither_selects_it_nor_widens_the_selection() {
    let sandbox = locked(&SANDBOX);
    let selection = sandbox.with(
        &["spec/lib/csv_exporter_spec.rb"],
        || sandbox.remove("spec/lib/csv_exporter_spec.rb"),
        || sandbox.selection(),
    );
    assert_eq!(selection["full"], false);
    assert!(
        !selection["skipped"]
            .as_array()
            .unwrap()
            .contains(&json!("spec/lib/csv_exporter_spec.rb"))
    );
    assert_eq!(selected_sorted(&selection), sorted(&MANDATORY));
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn renaming_a_model_selects_the_dependents_of_the_old_path() {
    let sandbox = locked(&SANDBOX);
    let source = sandbox.read("app/models/shelf_item.rb");
    let selection = sandbox.with(
        &[
            "app/models/shelf_item.rb",
            "app/models/shelf_item_renamed.rb",
        ],
        || {
            sandbox.remove("app/models/shelf_item.rb");
            sandbox.write("app/models/shelf_item_renamed.rb", &source);
        },
        || sandbox.selection(),
    );
    let chosen = selected(&selection);
    assert_eq!(selection["full"], false);
    assert_eq!(
        selection["changedFiles"],
        json!([
            "app/models/shelf_item.rb",
            "app/models/shelf_item_renamed.rb"
        ])
    );
    assert_eq!(missing(&chosen, &SHELF_ITEM_DEPENDENTS), none());
    assert_eq!(unexpected(&chosen, &UNRELATED), none());
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn moving_a_spec_selects_it_once_under_its_new_path() {
    let sandbox = locked(&SANDBOX);
    let source = sandbox.read("spec/lib/csv_exporter_spec.rb");
    let selection = sandbox.with(
        &[
            "spec/lib/csv_exporter_spec.rb",
            "spec/lib/moved_csv_exporter_spec.rb",
        ],
        || {
            sandbox.remove("spec/lib/csv_exporter_spec.rb");
            sandbox.write("spec/lib/moved_csv_exporter_spec.rb", &source);
        },
        || sandbox.selection(),
    );
    let chosen = selected(&selection);
    assert!(contains_spec(
        &chosen,
        "spec/lib/moved_csv_exporter_spec.rb"
    ));
    assert!(!contains_spec(&chosen, "spec/lib/csv_exporter_spec.rb"));
    assert!(has_reason(
        &selection,
        "spec/lib/moved_csv_exporter_spec.rb",
        &json!({"kind": "new-spec"})
    ));
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn changing_several_files_selects_the_union_of_their_dependents() {
    let sandbox = locked(&SANDBOX);
    let files = [
        "app/models/shelf_item.rb",
        "app/validators/hex_color_validator.rb",
    ];
    let selection = sandbox.with(
        &files,
        || append_changes(&sandbox, &files),
        || sandbox.selection(),
    );
    let chosen = selected(&selection);
    assert_eq!(selection["full"], false);
    assert_eq!(selection["changedFiles"], json!(files));
    assert_eq!(missing(&chosen, &SHELF_ITEM_DEPENDENTS), none());
    assert_eq!(missing(&chosen, &VALIDATOR_DEPENDENTS), none());
    assert_eq!(unexpected(&chosen, &UNRELATED), none());
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn records_every_changed_file_that_selected_a_spec() {
    let sandbox = locked(&SANDBOX);
    let files = ["app/models/shelf_item.rb", "app/models/shelf.rb"];
    let selection = sandbox.with(
        &files,
        || append_changes(&sandbox, &files),
        || sandbox.selection(),
    );
    let reasons = selection["selected"]["spec/models/shelf_spec.rb"]
        .as_array()
        .unwrap();
    let recorded = reasons
        .iter()
        .find(|reason| reason["kind"] == "dependency-changed")
        .unwrap();
    let listed = strings(&recorded["files"]);
    assert_eq!(missing(&listed, &files), none());
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn one_full_run_file_among_several_changes_selects_everything() {
    let sandbox = locked(&SANDBOX);
    let files = ["app/models/shelf_item.rb", "db/schema.rb", "README.md"];
    let selection = sandbox.with(
        &files,
        || append_changes(&sandbox, &files),
        || sandbox.selection(),
    );
    assert_eq!(selection["full"], true);
    assert!(
        selection["fullReason"]
            .as_str()
            .unwrap()
            .contains("db/schema.rb")
    );
}

fn selection_after_adding(file: &str) -> serde_json::Value {
    let sandbox = locked(&SANDBOX);
    sandbox.with(
        &[file],
        || sandbox.write(file, "raise \"boom\"\n"),
        || sandbox.selection(),
    )
}

macro_rules! new_boot_folder_file {
    ($name:ident, $file:expr) => {
        #[test]
        #[ignore = "needs Docker, Ruby and Postgres"]
        fn $name() {
            let selection = selection_after_adding($file);
            assert_eq!(selection["full"], true);
            assert!(
                selection["fullReason"]
                    .as_str()
                    .unwrap()
                    .contains(concat!("boot file added: ", $file))
            );
        }
    };
}

new_boot_folder_file!(
    a_new_initializer_selects_everything,
    "config/initializers/zz_new.rb"
);
new_boot_folder_file!(
    a_new_spec_support_file_selects_everything,
    "spec/support/zz_new.rb"
);
new_boot_folder_file!(
    a_new_nested_spec_support_file_selects_everything,
    "spec/support/shared/zz_new.rb"
);
new_boot_folder_file!(a_new_factory_selects_everything, "spec/factories/zz_new.rb");
new_boot_folder_file!(
    a_new_sql_function_selects_everything,
    "db/functions/zz_new.sql"
);

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_new_file_in_a_folder_that_holds_no_boot_files_selects_nothing_extra() {
    let sandbox = locked(&SANDBOX);
    let file = "app/models/zz_new.rb";
    let selection = sandbox.with(
        &[file],
        || sandbox.write(file, "class ZzNew\nend\n"),
        || sandbox.selection(),
    );
    assert_eq!(selection["full"], false);
    assert_eq!(selected_sorted(&selection), sorted(&MANDATORY));
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn ignored_files_among_several_changes_add_nothing() {
    let sandbox = locked(&SANDBOX);
    let only = sandbox.with(
        &["app/models/shelf_item.rb"],
        || append_change(&sandbox, "app/models/shelf_item.rb"),
        || selected_specs(&sandbox),
    );
    let both = sandbox.with(
        &["README.md", "app/models/shelf_item.rb"],
        || append_changes(&sandbox, &["README.md", "app/models/shelf_item.rb"]),
        || selected_specs(&sandbox),
    );
    assert_eq!(both, only);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn changing_a_gitignored_file_a_spec_read_selects_that_spec() {
    let sandbox = locked(&SANDBOX);
    let selection = sandbox.with(
        &[OVERRIDES],
        || sandbox.write(OVERRIDES, "theme: light\n"),
        || sandbox.selection(),
    );
    assert_eq!(selection["full"], false);
    assert_eq!(selection["changedFiles"], json!([OVERRIDES]));
    assert!(has_reason(
        &selection,
        "spec/lib/local_overrides_spec.rb",
        &json!({"kind": "dependency-changed", "files": [OVERRIDES]})
    ));
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn deleting_a_gitignored_file_a_spec_read_selects_that_spec() {
    let sandbox = locked(&SANDBOX);
    let chosen = sandbox.with(
        &[OVERRIDES],
        || sandbox.remove(OVERRIDES),
        || selected_specs(&sandbox),
    );
    assert!(contains_spec(&chosen, "spec/lib/local_overrides_spec.rb"));
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn changing_a_gitignored_file_no_spec_read_selects_nothing() {
    let sandbox = locked(&SANDBOX);
    let selection = sandbox.with(
        &[UNUSED_IGNORED],
        || sandbox.write(UNUSED_IGNORED, "unused: false\n"),
        || sandbox.selection(),
    );
    assert_eq!(selection["full"], false);
    assert_eq!(selected_sorted(&selection), sorted(&MANDATORY));
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn an_untouched_tree_selects_only_the_mandatory_specs() {
    let sandbox = locked(&SANDBOX);
    let selection = sandbox.selection();
    assert_eq!(selection["changedFiles"], json!([]));
    assert_eq!(selected_sorted(&selection), sorted(&MANDATORY));
}
