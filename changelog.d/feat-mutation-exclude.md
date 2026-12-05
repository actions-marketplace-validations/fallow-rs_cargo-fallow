### Added

- `cargo fallow mutants --exclude <ID>` runs no test with the mutant of that id
  and gives it the status `excluded`. No gate counts an excluded mutant. The
  flag can repeat. Thanks @arvidtorbjoernsen for the contribution.
