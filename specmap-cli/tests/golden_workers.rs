mod support_e2;

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn golden_selections_on_the_example_app_with_two_workers() {
    assert_eq!(support_e2::golden_failures(2), support_e2::no_failures());
}
