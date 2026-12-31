use specmap_test_utilities::oracle::recall::mutation_recall;

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn mutation_recall_selects_every_spec_that_fails_when_a_file_is_broken() {
    mutation_recall(|_| {}, |sandbox| sandbox.selection());
}
