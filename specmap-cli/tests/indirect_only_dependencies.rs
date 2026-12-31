mod support_e3;

use specmap_test_utilities::{Sandbox, SandboxOptions};
use std::sync::{LazyLock, Mutex};
use support_e3::*;

struct Case {
    reader: &'static str,
    direct: &'static str,
    chain: &'static [&'static str],
    target: &'static str,
    from: &'static str,
    to: &'static str,
}

const COMPUTED_AT_LOAD: Case = Case {
    reader: "spec/models/lending/hold_channel_spec.rb",
    direct: "app/models/lending/hold_channel.rb",
    chain: &[
        "app/models/lending/hold_channel.rb",
        "app/models/lending/feeds/suppliers.rb",
        "app/models/lending/feeds/supplier_registry/bulk_supplier.rb",
    ],
    target: "app/models/lending/feeds/supplier_registry/bulk_supplier.rb",
    from: "bulk? = true",
    to: "bulk? = false",
};

const MEMOIZED_AT_RUNTIME: Case = Case {
    reader: "spec/models/lending/quota_estimate_spec.rb",
    direct: "app/models/lending/feeds/source_regions.rb",
    chain: &[
        "app/models/lending/feeds/source_regions.rb",
        "app/models/lending/feeds/region_lists/atlas.rb",
    ],
    target: "app/models/lending/feeds/region_lists/atlas.rb",
    from: "%w[us de br]",
    to: "%w[us de]",
};

static SANDBOX: Shared = LazyLock::new(|| Mutex::new(Sandbox::create(SandboxOptions::default())));

fn reaches_the_reader_only_indirectly(case: &Case) {
    let sandbox = locked(&SANDBOX);
    let map = sandbox.test_map();
    let direct = &map.specs[case.reader];
    let links: Vec<bool> = case
        .chain
        .windows(2)
        .map(|pair| {
            map.indirect_dependencies
                .get(pair[0])
                .is_some_and(|targets| targets.iter().any(|target| target == pair[1]))
        })
        .collect();
    assert!(contains_spec(direct, case.direct));
    assert!(!contains_spec(direct, case.target));
    assert!(links.iter().all(|linked| *linked));
}

fn selects_the_reader_when_the_target_changes(case: &Case) {
    let sandbox = locked(&SANDBOX);
    let selection = sandbox.with(
        &[case.target],
        || {
            sandbox.write(
                case.target,
                &sandbox.read(case.target).replace(case.from, case.to),
            )
        },
        || sandbox.selection(),
    );
    assert_eq!(selection["full"], false);
    assert!(contains_spec(&selected(&selection), case.reader));
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_constant_computed_while_a_file_loads_reaches_the_reading_spec_only_indirectly() {
    reaches_the_reader_only_indirectly(&COMPUTED_AT_LOAD);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_constant_computed_while_a_file_loads_selects_the_reading_spec_when_the_target_changes() {
    selects_the_reader_when_the_target_changes(&COMPUTED_AT_LOAD);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_value_memoized_at_runtime_reaches_the_reading_spec_only_indirectly() {
    reaches_the_reader_only_indirectly(&MEMOIZED_AT_RUNTIME);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_value_memoized_at_runtime_selects_the_reading_spec_when_the_target_changes() {
    selects_the_reader_when_the_target_changes(&MEMOIZED_AT_RUNTIME);
}
