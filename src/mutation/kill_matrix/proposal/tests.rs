#![expect(
    clippy::expect_used,
    reason = "a test fails loudly when its setup does not work"
)]

use super::*;

pub fn test(name: &str, kills: &[&str]) -> MatrixTest {
    MatrixTest {
        test: name.to_owned(),
        kills: kills.iter().map(|id| (*id).to_owned()).collect(),
        unique_kills: Vec::new(),
        time_ms: None,
    }
}

fn timed(name: &str, kills: &[&str], ms: u64) -> MatrixTest {
    MatrixTest {
        time_ms: Some(ms),
        ..test(name, kills)
    }
}

/// The proposal by count, which needs no time.
fn of(tests: &[MatrixTest], pins: &[String], held: &[String]) -> Proposal {
    super::of(tests, pins, held, Weight::Count).expect("the proposal is made")
}

/// The proposal by time.
fn by_time(tests: &[MatrixTest], pins: &[String], held: &[String]) -> Result<Proposal, String> {
    super::of(tests, pins, held, Weight::Time)
}

fn removal(name: &str, covered_by: &[&str]) -> Removal {
    Removal {
        test: name.to_owned(),
        covered_by: covered_by.iter().map(|test| (*test).to_owned()).collect(),
    }
}

pub fn names(tests: &[&str]) -> Vec<String> {
    tests.iter().map(|test| (*test).to_owned()).collect()
}

#[test]
fn equal_kill_sets_remove_one_of_the_two() {
    let proposal = of(
        &[test("a", &["m1", "m2"]), test("b", &["m1", "m2"])],
        &[],
        &[],
    );
    assert_eq!(proposal.keep, names(&["a"]));
    assert_eq!(proposal.remove, vec![removal("b", &["a"])]);
}

#[test]
fn the_kept_tests_kill_each_mutant() {
    let proposal = of(
        &[
            test("a", &["m1", "m2"]),
            test("b", &["m2", "m3"]),
            test("c", &["m1"]),
            test("d", &["m3"]),
        ],
        &[],
        &[],
    );
    assert_eq!(proposal.keep, names(&["a", "b"]));
    assert_eq!(
        proposal.remove,
        vec![removal("c", &["a"]), removal("d", &["b"])]
    );
}

#[test]
fn a_later_pick_makes_an_earlier_pick_redundant() {
    // The cover picks `a` first, for its 4 mutants; `b` and `c` then kill each of them.
    let proposal = of(
        &[
            test("a", &["m1", "m2", "m3", "m4"]),
            test("b", &["m1", "m2", "m5"]),
            test("c", &["m3", "m4", "m6"]),
        ],
        &[],
        &[],
    );
    assert_eq!(proposal.keep, names(&["b", "c"]));
    assert_eq!(proposal.remove, vec![removal("a", &["b", "c"])]);
}

#[test]
fn a_pin_keeps_its_tests() {
    let tests = [test("p::b a", &["m1"]), test("p::b b", &["m1"])];
    let proposal = of(&tests, &names(&["b b"]), &[]);
    assert_eq!(proposal.keep, names(&["p::b b"]));
    assert_eq!(proposal.remove, vec![removal("p::b a", &["p::b b"])]);
    let both = of(&tests, &names(&["p::b"]), &[]);
    assert_eq!(both.keep, names(&["p::b a", "p::b b"]));
    assert!(both.remove.is_empty());
}

#[test]
fn a_pin_that_matches_no_test_is_named() {
    let proposal = of(&[test("a", &["m1"])], &names(&["a", "zz"]), &[]);
    assert_eq!(proposal.keep, names(&["a"]));
    assert_eq!(proposal.unmatched_pins, names(&["zz"]));
}

#[test]
fn a_held_test_stays_and_covers() {
    let tests = [test("a", &["m1"]), test("b", &["m1"])];
    let proposal = of(&tests, &[], &names(&["b"]));
    assert_eq!(proposal.keep, names(&["b"]));
    assert_eq!(proposal.remove, vec![removal("a", &["b"])]);
    assert!(proposal.unmatched_pins.is_empty(), "a held test is no pin");
}

#[test]
fn each_side_has_its_time_when_each_test_has_one() {
    let tests = [
        timed("e2e", &["m1", "m2", "m3"], 900),
        timed("u1", &["m1"], 1),
        timed("u2", &["m2"], 2),
        test("u3", &["m3"]),
    ];
    let proposal = of(&tests, &[], &[]);
    assert_eq!(proposal.keep, names(&["e2e"]));
    assert_eq!((proposal.keep_ms, proposal.remove_ms), (Some(900), None));
    // An empty side has no time.
    let alone = of(&[timed("a", &["m1"], 5)], &[], &[]);
    assert_eq!((alone.keep_ms, alone.remove_ms), (Some(5), None));
    let untimed = of(&[test("a", &["m1"])], &[], &[]);
    assert_eq!((untimed.keep_ms, untimed.remove_ms), (None, None));
}

#[test]
fn time_keeps_the_fast_tests_and_removes_the_slow_broad_one() {
    let tests = [
        timed("e2e", &["m1", "m2", "m3"], 900),
        timed("u1", &["m1"], 1),
        timed("u2", &["m2"], 2),
        timed("u3", &["m3"], 3),
    ];
    let count = of(&tests, &[], &[]);
    assert_eq!(count.keep, names(&["e2e"]));
    assert_eq!((count.keep_ms, count.remove_ms), (Some(900), Some(6)));
    let time = by_time(&tests, &[], &[]).expect("the proposal is made");
    assert_eq!(time.keep, names(&["u1", "u2", "u3"]));
    assert_eq!(time.remove, vec![removal("e2e", &["u1", "u2", "u3"])]);
    assert_eq!((time.keep_ms, time.remove_ms), (Some(6), Some(900)));
}

#[test]
fn a_tie_by_time_goes_to_the_first_name_and_no_time_is_one_ms() {
    // 2 kills in 2 ms and 1 kill in 1 ms weigh the same.
    let tie = [timed("a", &["m1", "m2"], 2), timed("b", &["m1"], 1)];
    let proposal = by_time(&tie, &[], &[]).expect("the proposal is made");
    assert_eq!(proposal.keep, names(&["a"]));
    // 0 ms counts as 1 ms, so `y` and `z` tie.
    let zero = [timed("y", &["m1"], 1), timed("z", &["m1"], 0)];
    let proposal = by_time(&zero, &[], &[]).expect("the proposal is made");
    assert_eq!(proposal.keep, names(&["y"]));
}

#[test]
fn the_last_pass_by_time_drops_the_slowest_redundant_pick() {
    // By time the cover picks b, a, c and d; then a and b each have kills that the
    // others have, but not both. The slower, a, goes. By count it picks a, c and d.
    let tests = [
        timed("a", &["m1", "m4"], 2),
        timed("b", &["m1", "m3"], 1),
        timed("c", &["m3", "m5"], 5),
        timed("d", &["m4", "m6"], 5),
    ];
    let time = by_time(&tests, &[], &[]).expect("the proposal is made");
    assert_eq!(time.keep, names(&["b", "c", "d"]));
    assert_eq!(time.remove, vec![removal("a", &["b", "d"])]);
    assert_eq!(time.keep_ms, Some(11));
    assert_eq!(of(&tests, &[], &[]).keep, names(&["a", "c", "d"]));
}

#[test]
fn time_refuses_a_weighed_test_with_no_time() {
    let tests = [timed("a", &["m1"], 1), test("b", &["m1"])];
    let err = by_time(&tests, &[], &[]).expect_err("the weight is refused");
    assert!(
        err.contains("1 of 2 tests have none (the first: b)"),
        "{err}"
    );
    // A pinned or held test is not weighed, so it needs no time.
    for (pins, held) in [(names(&["b"]), vec![]), (vec![], names(&["b"]))] {
        let proposal = by_time(&tests, &pins, &held).expect("the proposal is made");
        assert_eq!(proposal.keep, names(&["b"]));
        assert_eq!((proposal.keep_ms, proposal.remove_ms), (None, Some(1)));
    }
    // By count no time is needed.
    assert_eq!(of(&tests, &[], &[]).keep, names(&["a"]));
}

#[test]
fn large_times_saturate_without_overflow() {
    let tests = [
        timed("a", &["m1"], u64::MAX),
        timed("b", &["m2"], u64::MAX),
        timed("c", &["m1"], u64::MAX),
        timed("d", &["m2"], u64::MAX),
    ];
    let proposal = by_time(&tests, &[], &[]).expect("the proposal is made");
    assert_eq!(proposal.keep, names(&["a", "b"]));
    assert_eq!(proposal.keep_ms, Some(u64::MAX));
    assert_eq!(proposal.remove_ms, Some(u64::MAX));
}

#[test]
fn duplicate_unmatched_pins_appear_once_and_empty_pin_pins_nothing() {
    let tests = [test("a", &["m1"]), test("b", &["m1"])];
    let proposal = of(&tests, &names(&["zz", "zz", ""]), &[]);
    assert_eq!(proposal.keep, names(&["a"]));
    assert_eq!(proposal.remove, vec![removal("b", &["a"])]);
    assert_eq!(proposal.unmatched_pins, names(&["zz"]));
}

#[test]
fn unsorted_tests_give_the_same_sorted_proposal() {
    let sorted = [test("a", &["m1", "m2"]), test("b", &["m1", "m2"])];
    let reversed = [test("b", &["m1", "m2"]), test("a", &["m1", "m2"])];
    assert_eq!(of(&reversed, &[], &[]), of(&sorted, &[], &[]));
}
