mod support_e3;

use serde_json::json;
use specmap_test_utilities::{Sandbox, SandboxOptions};
use std::ops::Deref;
use std::sync::{LazyLock, Mutex, MutexGuard};
use support_e3::*;

static SANDBOX: Shared = LazyLock::new(|| {
    let sandbox = Sandbox::create(SandboxOptions::default());
    sandbox.git(&["add", "-A"]);
    sandbox.git(&["commit", "-q", "-m", "base"]);
    sandbox.git(&["branch", "-M", "base"]);
    sandbox.git(&["tag", "recorded"]);
    Mutex::new(sandbox)
});

struct Session(MutexGuard<'static, Sandbox>);

impl Deref for Session {
    type Target = Sandbox;

    fn deref(&self) -> &Sandbox {
        &self.0
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        self.0.git(&["checkout", "-q", "-f", "base"]);
        self.0.git(&["reset", "-q", "--hard", "recorded"]);
        self.0.git(&["clean", "-q", "-fd"]);
        let branches = self.0.git(&["branch", "--format=%(refname:short)"]);
        for branch in branches
            .lines()
            .filter(|name| !name.is_empty() && *name != "base")
        {
            self.0.git(&["branch", "-q", "-D", branch]);
        }
    }
}

fn session() -> Session {
    Session(locked(&SANDBOX))
}

fn edit_and_commit(sandbox: &Sandbox, file: &str, message: &str) {
    append_change(sandbox, file);
    sandbox.git(&["commit", "-q", "-am", message]);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_committed_change_selects_its_dependents() {
    let sandbox = session();
    sandbox.git(&["switch", "-q", "-c", "feature"]);
    edit_and_commit(&sandbox, "app/models/shelf_item.rb", "change shelf row");
    let chosen = selected_specs(&sandbox);
    assert_eq!(missing(&chosen, &SHELF_ITEM_DEPENDENTS), none());
    assert_eq!(unexpected(&chosen, &VALIDATOR_DEPENDENTS), none());
    assert_eq!(unexpected(&chosen, &UNRELATED), none());
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn switching_back_to_the_recorded_commit_selects_only_the_mandatory_specs() {
    let sandbox = session();
    sandbox.git(&["switch", "-q", "-c", "feature"]);
    edit_and_commit(&sandbox, "app/models/shelf_item.rb", "change shelf row");
    sandbox.git(&["switch", "-q", "base"]);
    let selection = sandbox.selection();
    assert_eq!(selection["changedFiles"], json!([]));
    assert_eq!(selected_sorted(&selection), sorted(&MANDATORY));
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_staged_but_uncommitted_change_selects_its_dependents() {
    let sandbox = session();
    append_change(&sandbox, "app/models/shelf_item.rb");
    sandbox.git(&["add", "app/models/shelf_item.rb"]);
    let chosen = selected_specs(&sandbox);
    assert_eq!(missing(&chosen, &SHELF_ITEM_DEPENDENTS), none());
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_change_that_is_staged_and_then_reverted_selects_nothing_extra() {
    let sandbox = session();
    let original = sandbox.read("app/models/shelf_item.rb");
    sandbox.write(
        "app/models/shelf_item.rb",
        &format!("{original}\n# change\n"),
    );
    sandbox.git(&["add", "app/models/shelf_item.rb"]);
    sandbox.write("app/models/shelf_item.rb", &original);
    let selection = sandbox.selection();
    assert_eq!(selection["changedFiles"], json!([]));
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_stash_and_pop_round_trip_selects_the_same_specs_as_the_plain_change() {
    let sandbox = session();
    append_change(&sandbox, "app/models/shelf_item.rb");
    let plain = selected_specs(&sandbox);
    sandbox.git(&["stash", "push", "-q", "-m", "e2e-round-trip"]);
    assert_eq!(sandbox.selection()["changedFiles"], json!([]));
    sandbox.git(&["stash", "pop", "-q"]);
    assert_eq!(selected_specs(&sandbox), plain);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_rebase_combines_the_changes_of_both_branches() {
    let sandbox = session();
    sandbox.git(&["switch", "-q", "-c", "feature"]);
    edit_and_commit(&sandbox, "app/models/shelf_item.rb", "change shelf row");
    sandbox.git(&["switch", "-q", "base"]);
    edit_and_commit(
        &sandbox,
        "app/validators/hex_color_validator.rb",
        "change validator",
    );
    sandbox.git(&["switch", "-q", "feature"]);
    sandbox.git(&["rebase", "-q", "base"]);
    let selection = sandbox.selection();
    let chosen = selected(&selection);
    assert_eq!(
        selection["changedFiles"],
        json!([
            "app/models/shelf_item.rb",
            "app/validators/hex_color_validator.rb"
        ])
    );
    assert_eq!(missing(&chosen, &SHELF_ITEM_DEPENDENTS), none());
    assert_eq!(missing(&chosen, &VALIDATOR_DEPENDENTS), none());
    assert_eq!(unexpected(&chosen, &UNRELATED), none());
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_merge_commit_selects_the_changes_brought_in_by_the_merge() {
    let sandbox = session();
    sandbox.git(&["switch", "-q", "-c", "feature"]);
    edit_and_commit(&sandbox, "app/models/shelf_item.rb", "change shelf row");
    sandbox.git(&["switch", "-q", "base"]);
    sandbox.git(&["merge", "-q", "--no-ff", "-m", "merge feature", "feature"]);
    let chosen = selected_specs(&sandbox);
    assert_eq!(missing(&chosen, &SHELF_ITEM_DEPENDENTS), none());
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_file_removed_with_git_rm_selects_its_dependents() {
    let sandbox = session();
    sandbox.git(&["rm", "-q", "app/validators/hex_color_validator.rb"]);
    let chosen = selected_specs(&sandbox);
    assert_eq!(missing(&chosen, &VALIDATOR_DEPENDENTS), none());
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_file_renamed_with_git_mv_selects_the_dependents_of_the_old_path() {
    let sandbox = session();
    sandbox.git(&[
        "mv",
        "app/validators/hex_color_validator.rb",
        "app/validators/hex_colour_validator.rb",
    ]);
    let chosen = selected_specs(&sandbox);
    assert_eq!(missing(&chosen, &VALIDATOR_DEPENDENTS), none());
}
