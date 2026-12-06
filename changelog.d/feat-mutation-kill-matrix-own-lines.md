### Added

- `cargo fallow mutants --kill-matrix` adds `own_lines` to `kill_matrix`: the
  number of lines outside test code that only each test executes. The human
  output shows the count beside each candidate. Thanks @arvidtorbjoernsen for
  the contribution.
