### Added

- `cargo fallow mutants --kill-matrix` runs each selected test of a mutant to
  its end and records every test that kills it. Each row gets `killers`, and
  the report gets `kill_matrix` with per-test kills, unique kills, and
  redundant test candidates. An incomplete matrix gives no candidate. Thanks
  @arvidtorbjoernsen for the contribution.
