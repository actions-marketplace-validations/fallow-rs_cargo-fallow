### Added

- The kill matrix gives a removal proposal: the tests to remove together, and
  for each one the kept tests that kill its mutants. `--keep <TEST>` keeps each
  test whose name contains the value.
- Each test of the kill matrix gets its time. `--weight time` picks the kept
  tests by the mutants that they kill for each millisecond of their time.
- `cargo fallow mutants --from-report <PATH>` makes the proposal again from the
  JSON report of a `--kill-matrix` run, with other `--keep` or `--weight`
  values. It compiles nothing and runs no test. Thanks @arvidtorbjoernsen for
  the contribution.
