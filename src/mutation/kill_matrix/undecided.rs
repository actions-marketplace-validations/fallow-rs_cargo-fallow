//! The mutants with no complete list of killers. A test that ran with such a
//! mutant can hold its only kill, so it is no candidate, and the proposal keeps
//! it. A mutant runs only the tests that the coverage map selects for it, so a test
//! that did not run with it holds none of its kills. When the run knows the tests
//! of each such mutant, only those tests are in doubt. A mutant excluded by
//! `--exclude` does not run, but the coverage map gives the tests that would run
//! with it, so only those are in doubt too. A mutant with each test, one that comes
//! from the journal, and a mutant that did not run, leave the whole matrix
//! incomplete.

use std::collections::BTreeSet;

use crate::mutation::report::MutantRow;
use crate::mutation::status::Status;
use crate::mutation::testrun::Suite;

/// The statuses with no complete list of killers, with singular and plural
/// reason text.
pub const UNDECIDED: [(Status, &str, &str); 5] = [
    (Status::Timeout, "timed out", "timed out"),
    (
        Status::RuntimeError,
        "had a runtime error",
        "had a runtime error",
    ),
    (Status::Flaky, "was flaky", "were flaky"),
    (Status::Pending, "did not run", "did not run"),
    (Status::Excluded, "was excluded", "were excluded"),
];

/// The statuses whose doubt the tests of the mutant bound: the mutant ran, or
/// `--exclude` named it and the coverage map gives its tests.
pub const PER_TEST: [Status; 4] = [
    Status::Timeout,
    Status::RuntimeError,
    Status::Flaky,
    Status::Excluded,
];

/// What the undecided mutants of a run leave in doubt.
#[derive(Debug, Default)]
pub struct Doubt {
    /// Why the whole matrix is incomplete.
    pub reasons: Vec<String>,
    /// The undecided mutants whose tests the run knows, in words.
    pub bounded: Vec<String>,
    /// The tests that ran with those mutants.
    pub tests: BTreeSet<String>,
}

/// The doubt of `rows`.
pub fn of(rows: &[MutantRow]) -> Doubt {
    let mut doubt = Doubt::default();
    for (status, singular, plural) in UNDECIDED {
        let (mut bounded, mut whole) = (0, 0);
        for row in rows.iter().filter(|row| row.status == status) {
            match &row.covering {
                Some(tests) if PER_TEST.contains(&status) => {
                    if !tests.is_empty() {
                        bounded += 1;
                        doubt.tests.extend(tests.iter().cloned());
                    }
                }
                _ => whole += 1,
            }
        }
        if whole > 0 {
            doubt.reasons.push(reason(whole, singular, plural));
        }
        if bounded > 0 {
            doubt.bounded.push(reason(bounded, singular, plural));
        }
    }
    doubt
}

/// `count` mutants and their reason, in the singular or the plural.
fn reason(count: usize, singular: &str, plural: &str) -> String {
    let words = if count == 1 { singular } else { plural };
    format!("{count} {} {words}", noun(count))
}

/// The noun of `count` mutants.
pub const fn noun(count: usize) -> &'static str {
    if count == 1 { "mutant" } else { "mutants" }
}

/// The doctests that passed in a baseline, as `parse_doctests` names them.
pub fn passing_doctests(suite: &Suite) -> Vec<String> {
    suite
        .passes
        .iter()
        .filter(|&(_, &passes)| passes > 0)
        .map(|(name, _)| name.clone())
        .collect()
}

/// The tests selected for a mutant, as the kill matrix names them: the nextest
/// tests of its filter and the doctests from each tier that can run them,
/// without duplicate names. `None` when each nextest test ran.
pub fn covering<'a>(
    tests: Option<&[String]>,
    doctest_tiers: impl IntoIterator<Item = &'a [String]>,
) -> Option<Vec<String>> {
    let mut out: Vec<String> = tests?.iter().map(|name| name.replace('$', " ")).collect();
    for doctests in doctest_tiers {
        for name in doctests {
            let named = name.replace('$', " ");
            if !out.contains(&named) {
                out.push(named);
            }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_undecided_mutant_covers_its_filter_and_the_doctests() {
        let doctests = ["src/lib.rs - f".to_owned()];
        let filter = ["p::b$one".to_owned()];
        assert_eq!(
            covering(Some(&filter), [&doctests[..]]),
            Some(vec!["p::b one".to_owned(), "src/lib.rs - f".to_owned()])
        );
        assert_eq!(covering(None, [&doctests[..]]), None, "each test ran");
    }

    #[test]
    fn covering_keeps_schema_doctests_when_clean_doctests_are_empty() {
        let filter = ["p::b$one".to_owned()];
        let clean: [String; 0] = [];
        let schema = ["src/lib.rs - f".to_owned(), "src/lib.rs - g".to_owned()];
        assert_eq!(
            covering(Some(&filter), [&clean[..], &schema[..]]),
            Some(vec![
                "p::b one".to_owned(),
                "src/lib.rs - f".to_owned(),
                "src/lib.rs - g".to_owned(),
            ])
        );
        let shared = ["src/lib.rs - f".to_owned()];
        assert_eq!(
            covering(Some(&filter), [&shared[..], &schema[..]]),
            Some(vec![
                "p::b one".to_owned(),
                "src/lib.rs - f".to_owned(),
                "src/lib.rs - g".to_owned(),
            ])
        );
        assert_eq!(covering(None, [&clean[..], &schema[..]]), None);
    }

    #[test]
    fn a_dollar_sign_in_a_doctest_path_matches_the_killer_name() {
        let doctests = ["src/bill$usd.rs - price".to_owned()];
        let filter = ["p::b$one".to_owned()];
        assert_eq!(
            covering(Some(&filter), [&doctests[..]]),
            Some(vec![
                "p::b one".to_owned(),
                "src/bill usd.rs - price".to_owned(),
            ])
        );
    }

    #[test]
    fn passing_doctests_skips_baseline_failures() {
        let mut doc = Suite {
            status: crate::mutation::testrun::SuiteStatus::Completed,
            pass: 1,
            fail: 1,
            ignored: 0,
            elapsed_ms: 0,
            passes: std::collections::BTreeMap::from([
                ("src/lib.rs - fails".to_owned(), 0),
                ("src/lib.rs - ok".to_owned(), 1),
            ]),
            failed: vec!["src/lib.rs - fails".to_owned()],
            times: std::collections::BTreeMap::new(),
            timed_out: BTreeSet::new(),
            started: 2,
        };
        assert_eq!(passing_doctests(&doc), ["src/lib.rs - ok"]);
        doc.passes.insert("src/lib.rs - ok".to_owned(), 0);
        assert!(passing_doctests(&doc).is_empty());
    }
}
