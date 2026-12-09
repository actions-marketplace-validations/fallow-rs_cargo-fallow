### Fixed

- `cargo fallow visibility` no longer reports `dead-public` for an item that
  only a format string captures, as in `format!("{label:>width$}")`. A string
  in macro tokens or an attribute now counts its captured names. Thanks
  @arvidtorbjoernsen for the fix.
