//! The removal proposal of a complete kill matrix: one set of tests to remove
//! together so the kept tests still kill each killed mutant.
//!
//! Two candidates with equal kill sets cover each other. Removing both removes
//! the last test of their mutants. The proposal picks the tests to keep instead.
//! The tests that `--keep` names and the inconclusive tests of the matrix stay
//! first. Then a greedy set cover adds the test that kills the most uncovered
//! mutants until the kept tests cover all killed mutants. A last pass removes
//! each picked test whose kills the other kept tests cover. The result is small,
//! not always the smallest set. Each removed test names the kept tests that kill
//! its mutants.
//!
//! With `--weight time`, the cover adds the test that kills the most uncovered
//! mutants per millisecond of its baseline time. The last pass checks the
//! slowest picked test first. A slow test whose kills faster tests cover is then
//! the one to remove.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::MatrixTest;

/// What the cover of the proposal weighs.
#[derive(
    Debug,
    Clone,
    Copy,
    Default,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    clap::ValueEnum,
)]
#[serde(rename_all = "snake_case")]
pub enum Weight {
    /// The mutants that a test kills and no kept test kills.
    #[default]
    Count,
    /// Those mutants per millisecond of the baseline time of the test.
    Time,
}

impl Weight {
    #[allow(
        clippy::trivially_copy_pass_by_ref,
        reason = "serde passes a reference"
    )]
    fn is_count(&self) -> bool {
        *self == Self::Count
    }
}

/// One test that the proposal removes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Removal {
    /// The test, as `killed_by` names it.
    pub test: String,
    /// The kept tests that kill the mutants of this test, sorted by name.
    pub covered_by: Vec<String>,
}

/// The tests to keep and the tests to remove together.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Proposal {
    /// What the cover weighs. Absent for `count`.
    #[serde(default, skip_serializing_if = "Weight::is_count")]
    pub weight: Weight,
    /// The tests with kills that the proposal keeps, sorted by name.
    pub keep: Vec<String>,
    /// The tests with kills that the proposal removes, sorted by name.
    pub remove: Vec<Removal>,
    /// The `--keep` values that match no test with kills.
    pub unmatched_pins: Vec<String>,
    /// The baseline time of the kept tests together, in milliseconds. Absent when
    /// a kept test has no time, or none is kept.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keep_ms: Option<u64>,
    /// The baseline time of the tests to remove together, in milliseconds. Absent
    /// when a test to remove has no time, or none is removed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remove_ms: Option<u64>,
}

/// Makes the proposal for `tests`. Each test whose name contains a value in
/// `pins` stays, and each test that `held` names.
///
/// # Errors
///
/// Returns an error when `weight` is `time` and a weighed test has no time.
/// Doctests and older reports have no baseline time.
pub fn of(
    tests: &[MatrixTest],
    pins: &[String],
    held: &[String],
    weight: Weight,
) -> Result<Proposal, String> {
    let mut ordered: Vec<&MatrixTest> = tests.iter().collect();
    ordered.sort_by(|a, b| a.test.cmp(&b.test));
    let kills: Vec<BTreeSet<&str>> = ordered
        .iter()
        .map(|test| test.kills.iter().map(String::as_str).collect())
        .collect();
    let pinned: Vec<bool> = ordered
        .iter()
        .map(|test| {
            held.contains(&test.test)
                || pins
                    .iter()
                    .any(|pin| !pin.is_empty() && test.test.contains(pin.as_str()))
        })
        .collect();
    let cost = costs(&ordered, &pinned, weight)?;
    let universe: BTreeSet<&str> = kills.iter().flatten().copied().collect();
    let mut kept: BTreeSet<usize> = (0..ordered.len()).filter(|&i| pinned[i]).collect();
    let mut covered: BTreeSet<&str> = kept.iter().flat_map(|&i| &kills[i]).copied().collect();
    while covered != universe {
        // Pick the largest gain per cost. The first test by name breaks a tie.
        let mut best: Option<(usize, u128)> = None;
        for i in (0..ordered.len()).filter(|i| !kept.contains(i)) {
            let gain = kills[i].difference(&covered).count() as u128;
            if gain > 0 && best.is_none_or(|(b, b_gain)| gain * cost[b] > b_gain * cost[i]) {
                best = Some((i, gain));
            }
        }
        let Some((best, _)) = best else {
            break;
        };
        kept.insert(best);
        covered.extend(&kills[best]);
    }
    // A later pick can make an earlier pick redundant. Check the costliest pick
    // first, and among equal costs check the last by name.
    let mut order: Vec<usize> = kept.iter().copied().collect();
    order.sort_by_key(|&i| std::cmp::Reverse((cost[i], i)));
    for i in order {
        if pinned[i] {
            continue;
        }
        let others: BTreeSet<&str> = kept
            .iter()
            .filter(|&&j| j != i)
            .flat_map(|&j| &kills[j])
            .copied()
            .collect();
        if kills[i].is_subset(&others) {
            kept.remove(&i);
        }
    }
    let removed: Vec<usize> = (0..ordered.len()).filter(|i| !kept.contains(i)).collect();
    // An empty side has no time, so a report with no times gains no time field.
    let total = |picked: &mut dyn Iterator<Item = &usize>| {
        let times: Option<Vec<u64>> = picked.map(|&i| ordered[i].time_ms).collect();
        times
            .filter(|times| !times.is_empty())
            .map(|times| times.iter().copied().fold(0u64, u64::saturating_add))
    };
    let mut seen_unmatched = BTreeSet::new();
    let unmatched_pins = pins
        .iter()
        .filter(|pin| {
            !pin.is_empty()
                && !ordered.iter().any(|test| test.test.contains(pin.as_str()))
                && seen_unmatched.insert(pin.as_str())
        })
        .cloned()
        .collect();
    Ok(Proposal {
        weight,
        keep: kept.iter().map(|&i| ordered[i].test.clone()).collect(),
        remove: removed
            .iter()
            .map(|&i| Removal {
                test: ordered[i].test.clone(),
                covered_by: kept
                    .iter()
                    .filter(|&&j| !kills[i].is_disjoint(&kills[j]))
                    .map(|&j| ordered[j].test.clone())
                    .collect(),
            })
            .collect(),
        unmatched_pins,
        keep_ms: total(&mut kept.iter()),
        remove_ms: total(&mut removed.iter()),
    })
}

/// The cost of each test: 1 by count, its time by time (at least 1 ms). A pinned
/// or held test is not weighed, so it needs no time.
fn costs(tests: &[&MatrixTest], pinned: &[bool], weight: Weight) -> Result<Vec<u128>, String> {
    if weight == Weight::Count {
        return Ok(vec![1; tests.len()]);
    }
    let missing: Vec<&str> = tests
        .iter()
        .zip(pinned)
        .filter(|&(test, &pinned)| !pinned && test.time_ms.is_none())
        .map(|(test, _)| test.test.as_str())
        .collect();
    if let Some(first) = missing.first() {
        return Err(format!(
            "`--weight time` needs the baseline time of each test that it weighs, and {} of {} \
             tests have none (the first: {first}). A doctest has no time, and a report of a \
             run before the times has none: pin such a test with `--keep`, or weigh by `count`",
            missing.len(),
            tests.len()
        ));
    }
    Ok(tests
        .iter()
        .map(|test| u128::from(test.time_ms.unwrap_or(0).max(1)))
        .collect())
}

// The replay's tests make their matrix with `test` and `names` of these tests.
#[cfg(test)]
pub(super) mod tests;
