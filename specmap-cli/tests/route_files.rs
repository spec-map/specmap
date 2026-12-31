mod support_e3;

use specmap_test_utilities::{Sandbox, SandboxOptions};
use std::sync::{LazyLock, Mutex};
use support_e3::*;

const API_ROUTES: &str = "config/routes/api.rb";
const ROUTING_SPEC: &str = "spec/routing/api_routing_spec.rb";
const REQUEST_SPEC: &str = "spec/requests/api/shelves_spec.rb";
const URL_SPEC: &str = "spec/services/shelves/export_link_spec.rb";
const UNRELATED_SPEC: &str = "spec/services/shelves/export_spec.rb";

static SANDBOX: Shared = LazyLock::new(|| Mutex::new(Sandbox::create(SandboxOptions::default())));

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn is_a_boot_file() {
    let sandbox = locked(&SANDBOX);
    assert!(contains_spec(&sandbox.test_map().root, API_ROUTES));
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn selects_the_specs_that_dispatch_requests_or_build_urls_and_every_one_that_fails() {
    let sandbox = locked(&SANDBOX);
    let (selection, failed) = sandbox.with(
        &[API_ROUTES],
        || {
            sandbox.write(
                API_ROUTES,
                &sandbox
                    .read(API_ROUTES)
                    .replace("get :export", "get :download"),
            )
        },
        || (sandbox.selection(), sandbox.run_all().failed),
    );
    let chosen = selected(&selection);
    let failed_names: Vec<&str> = failed.iter().map(String::as_str).collect();
    assert_eq!(selection["full"], false);
    assert_eq!(
        missing(&failed, &[ROUTING_SPEC, REQUEST_SPEC, URL_SPEC]),
        none()
    );
    assert_eq!(missing(&chosen, &failed_names), none());
    assert!(has_reason(
        &selection,
        URL_SPEC,
        &serde_json::json!({"kind": "route-changed", "files": [API_ROUTES]})
    ));
    assert!(!contains_spec(&chosen, UNRELATED_SPEC));
}
