# Probes for the review of PR 9015

- `bat/`: a crate of its own, built against a tree. `Cargo.toml.tmpl` has `TREE` for the
  tree's path (`Cargo.toml.head-example` is the head's, with every `[[test]]` listed); add
  `--features base` for the merge base's API (`About`, `WallRoots::Two(ts, slack)`).
  Run: `CAD_TOLERANCE_EPS=<eps> cargo test --release --test <name>`, stdout to a `.tsv`.
  Tests: `direct` (wall, sphere: ray reader and edge door), `cone`, `contain`
  (`RV_ONLY=<bodies>`, `RV_REPS`), `pair` (line x line), `ival` (the boxed ray at
  `Interval`: MAJOR 1's `along` family), `wedge`, `boxhole` (did not get past the profile door).
- Oracles (need `mpmath`): `oracle.py < direct.tsv`; `oracle_cone.py base.tsv head.tsv`;
  `oracle_pair.py base.tsv head.tsv`; `judge_ct.py base.tsv head.tsv` (containment).
  Helpers, run beside `oracle.py`: `cmp.py base head` (moved outside the band),
  `indep.py`, `p2.py`, `floor.py`, `pairerr.py`.
- `mut/`: `apply.py M1..M8` plants a mutant (`MUT_ROOT` names the tree), `run.sh` and
  `m8.sh` are the drivers as run; their paths are the reviewing machine's.
