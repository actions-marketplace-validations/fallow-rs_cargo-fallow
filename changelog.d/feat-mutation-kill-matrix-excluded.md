### Changed

- `cargo fallow mutants --kill-matrix` keeps the kill matrix complete when
  `--exclude` names a mutant that the coverage map selects tests for. Only those
  tests are inconclusive, as for a timeout, and the other tests can be
  candidates. Without a map, or when the map selects each test, the matrix is
  still incomplete. Thanks @arvidtorbjoernsen for the contribution.
