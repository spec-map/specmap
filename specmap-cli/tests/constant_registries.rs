mod support_e3;

use serde_json::Value;
use specmap_test_utilities::{Sandbox, SandboxOptions};
use std::sync::{LazyLock, Mutex};
use support_e3::*;

const REGISTRY: &str = "config/release_flags.rb";
const ALL_FLAGS_SPEC: &str = "spec/config/release_flags_spec.rb";
const GATE_SPEC: &str = "spec/services/release_gate_spec.rb";
const UNRELATED_SPEC: &str = "spec/models/shelf_spec.rb";

static SANDBOX: Shared = LazyLock::new(|| Mutex::new(Sandbox::create(SandboxOptions::default())));

fn select_after(edit: impl FnOnce(&str) -> String) -> Value {
    let sandbox = locked(&SANDBOX);
    sandbox.with(
        &[REGISTRY],
        || sandbox.write(REGISTRY, &edit(&sandbox.read(REGISTRY))),
        || sandbox.selection(),
    )
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn is_a_boot_file_and_the_map_keeps_a_snapshot_of_it() {
    let sandbox = locked(&SANDBOX);
    let map = sandbox.test_map();
    let snapshot: Vec<String> = map.registries[REGISTRY].keys().cloned().collect();
    assert!(contains_spec(&map.root, REGISTRY));
    assert_eq!(
        missing(
            &snapshot,
            &["VALUES", "DESCRIPTIONS", "WEEKLY_DIGEST_V2", "BULK_INVITES"]
        ),
        none()
    );
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn selects_only_the_specs_that_mention_the_collections_for_an_added_flag() {
    let selection = select_after(|source| {
        source
            .replace(
                "BULK_INVITES = :bulk_invites,",
                "BULK_INVITES = :bulk_invites,\n    DARK_MODE = :dark_mode,",
            )
            .replace(
                "BULK_INVITES => \"Invite many members at once\",",
                "BULK_INVITES => \"Invite many members at once\",\n    DARK_MODE => \"Dark theme\",",
            )
    });
    let chosen = selected(&selection);
    let mentioned = selection["selected"][ALL_FLAGS_SPEC]
        .as_array()
        .unwrap()
        .iter()
        .any(|reason| reason["kind"] == "constant-mentioned" && reason["registry"] == REGISTRY);
    assert_eq!(selection["full"], false);
    assert!(mentioned);
    assert!(!contains_spec(&chosen, GATE_SPEC));
    assert!(!contains_spec(&chosen, UNRELATED_SPEC));
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn selects_the_specs_that_use_a_flag_whose_value_changed() {
    let selection = select_after(|source| {
        source.replace(
            "WEEKLY_DIGEST_V2 = :weekly_digest_v2,",
            "WEEKLY_DIGEST_V2 = :weekly_digest_v3,",
        )
    });
    let chosen = selected(&selection);
    assert_eq!(selection["full"], false);
    assert_eq!(missing(&chosen, &[GATE_SPEC, ALL_FLAGS_SPEC]), none());
    assert!(!contains_spec(&chosen, UNRELATED_SPEC));
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn runs_everything_when_a_change_is_not_a_constant_line() {
    let selection = select_after(|source| {
        let trimmed = source.strip_suffix("end\n").unwrap();
        format!("{trimmed}  def self.all = VALUES\nend\n")
    });
    assert_eq!(selection["full"], true);
    assert_eq!(
        selection["fullReason"],
        format!("boot file changed: {REGISTRY}")
    );
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn selects_nothing_for_a_comment() {
    let selection = select_after(|source| format!("# Release flags\n{source}"));
    let chosen = selected(&selection);
    assert_eq!(selection["full"], false);
    assert!(!contains_spec(&chosen, GATE_SPEC));
    assert!(!contains_spec(&chosen, ALL_FLAGS_SPEC));
}
