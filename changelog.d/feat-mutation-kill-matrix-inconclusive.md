### Changed

- `cargo fallow mutants --kill-matrix` keeps the kill matrix complete when a
  timeout, runtime error or flaky mutant has a known set of selected tests.
  The report lists those mutants in `kill_matrix.undecided` and their tests in
  `kill_matrix.inconclusive`. Inconclusive tests are not candidates, and the
  removal proposal keeps each one with kills. Thanks @arvidtorbjoernsen for the
  contribution.
