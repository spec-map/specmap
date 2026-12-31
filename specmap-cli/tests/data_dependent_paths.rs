mod support_e3;

use specmap_test_utilities::{Sandbox, SandboxOptions};
use std::collections::BTreeMap;
use support_e3::*;

const SPEC: &str = "spec/services/reports/weekly_digest_spec.rb";
const RICH: &str = "app/services/reports/rich_formatter.rb";

fn report_format(format: &str) -> BTreeMap<String, String> {
    BTreeMap::from([("EXAMPLE_REPORT_FORMAT".to_string(), format.to_string())])
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn keeps_a_dependency_seen_in_an_earlier_run_after_a_run_that_took_the_other_path() {
    let sandbox = Sandbox::create(SandboxOptions::default());
    let record = sandbox.cli_with_env(&["map"], &report_format("rich"));
    let recorded = sandbox.test_map().specs[SPEC].clone();

    sandbox.write(SPEC, &format!("{}\n", sandbox.read(SPEC)));
    let run = sandbox.cli_with_env(&["run"], &report_format("plain"));

    let selection = sandbox.with(
        &[RICH],
        || append_change(&sandbox, RICH),
        || sandbox.selection(),
    );
    assert_eq!(record.exit_code, 0);
    assert!(contains_spec(&recorded, RICH));
    assert_eq!(run.exit_code, 0);
    assert_eq!(selection["full"], false);
    assert!(contains_spec(&selected(&selection), SPEC));
}
