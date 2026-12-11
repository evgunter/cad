# The claim-types unit's per-decision meter

Tools, not product code. `apply_meter.py <checkout>` patches a checkout's
`geom_core::k_stats` so every named decision is counted per (predicate,
outcome) and written per process (headed by its test) into `$CT_METER`.
`run.sh` runs one crate's `--profile ci` suite at one ε with the seed
pinned. `tally.py <dir>` compares `<dir>/base/<run>` against
`<dir>/head/<run>` per (predicate, outcome); `pertest.py <dir> <run>`
compares per test, against a second base run in `<dir>/base2/<run>` as
the control. `mutants.py` plants the claim doors' mutants and runs
`claim::rows`.
