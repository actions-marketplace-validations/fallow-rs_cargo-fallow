### Added

- `cargo fallow mutants` now generates return-value mutants for references,
  arrays and `impl Iterator`. It also mutates match guards in matches with no
  catch-all arm. It adds `deleted-struct-field` for struct expressions with a
  base, and mutates closure bodies in `const` and `static` items. Thanks
  @arvidtorbjoernsen for the contribution.

### Fixed

- `cargo fallow mutants` no longer treats an `x @ pat` match arm as a
  catch-all. A match with no other catch-all arm no longer gets deleted arms
  that do not compile. Thanks @arvidtorbjoernsen for the fix.
