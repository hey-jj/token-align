mod common;

#[test]
fn every_vector_is_byte_stable_across_runs() {
    for case in common::cases() {
        let first = common::run(&case);
        let second = common::run(&case);
        assert_eq!(first, second, "case {} changed between runs", case.id);
    }
}
