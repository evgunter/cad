# Review probes of PR 9629 at 7ed4e2f4d9 (not for merge)

- `crates/topo/src/cover.rs`, `crates/topo/src/clearance.rs`: mutants
  behind `RSN_MUTANT` (`old`, `noslack`, `allkinds`, `noclose`,
  `noclose-deep`) and `RSN_SHORT_LO` / `RSN_SHORT_HI` (radians cut off a
  cylinder window's ends). Unset, the code is the head's.
- `crates/topo/src/clearance/review_share_nothing_probe.rs`: tilted-rim
  cylinder patches through `window_of`, both scalars.
- `crates/sweep/tests/review_share_nothing_probe.rs`: the fillet body
  and boss-and-bar booleans, as built and moved.
- `env.sh` is the gate's `test` env; `run.sh <log> <profile> <filter> [VAR=..]`
  runs one filter; `mutants.sh` is the mutant loop. Paths in them are
  the reviewer's box's.
- `*.txt`: what each probe printed at the head; `mutants.txt`: the rows
  each mutant turned red.
