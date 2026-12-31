use regex::Regex;
use serde_json::Value;
use specmap_test_utilities::{Sandbox, SandboxOptions};

const CONFIG: &str = ".specmap/specmap.yml";
const META: &str = ".specmap/map/meta.json";

fn sandbox_with_old_map(limit: Option<u64>) -> Sandbox {
    let sandbox = Sandbox::create(SandboxOptions::default());
    sandbox.record();
    let created = Regex::new(r#""createdAt":\s*"[^"]*""#).unwrap();
    let meta = created
        .replace(
            &sandbox.read(META),
            r#""createdAt": "2020-01-01T00:00:00.000Z""#,
        )
        .into_owned();
    sandbox.write(META, &meta);
    if let Some(hours) = limit {
        let config = sandbox.read(CONFIG) + &format!("max_map_age_hours: {hours}\n");
        sandbox.write(CONFIG, &config);
    }
    sandbox
}

fn plan(sandbox: &Sandbox) -> Value {
    sandbox.selection()
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr4_an_old_map_runs_every_spec_when_a_limit_is_set() {
    assert_eq!(plan(&sandbox_with_old_map(Some(25)))["full"], true);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr4_an_old_map_says_how_old_it_is_and_the_limit() {
    let selection = plan(&sandbox_with_old_map(Some(25)));
    let reason = selection["fullReason"].as_str().unwrap();
    assert!(reason.ends_with("old, over the max_map_age_hours limit of 25h"));
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr4_an_old_map_still_selects_when_no_limit_is_set() {
    assert_eq!(plan(&sandbox_with_old_map(None))["full"], false);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn fr4_running_over_a_stale_map_records_a_fresh_one() {
    let sandbox = sandbox_with_old_map(Some(25));
    sandbox.cli(&["run"]);
    assert_eq!(plan(&sandbox)["full"], false);
}
