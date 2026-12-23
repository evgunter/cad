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

What the meter cannot see: it hooks `k_stats::classify_quoting`, so it
counts every decision that goes through a named `k_stats` door and none
that do not: a raw `sign_within` (every `NO-DECISION` site, the claim
module's exact order among them), a margin whose value moved under an
unchanged sign, and two decisions of one name trading outcomes inside
one test. `apply_meter.py` refuses a checkout that is not a linked
(scratch) worktree.
