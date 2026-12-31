mod support_e3;

use specmap_test_utilities::{Sandbox, SandboxOptions};
use std::collections::BTreeMap;
use support_e3::*;

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn keeps_app_files_out_of_the_root_set_when_the_shell_sets_ci() {
    let sandbox = Sandbox::create(SandboxOptions::default());
    let env = BTreeMap::from([("CI".to_string(), "1".to_string())]);
    let result = sandbox.cli_with_env(&["map"], &env);
    assert_eq!(result.exit_code, 0);
    assert!(!contains_spec(
        &sandbox.test_map().root,
        "app/models/shelf_item.rb"
    ));
}
