# Review probes of PR 11845 (never merged)

- `crates/geom-brep/tests/review_11845_family.rs`: the drawn family through the
  two public doors. It runs on main too (copy the file and its `[[test]]`).
  `cargo test -p geom-brep --test review_11845 <row> -- --ignored --nocapture`
- `compare_records.py head.txt main.txt`: the box rows of two trees.
- `runtime-mutants.patch`: `REVIEW_MUTANT=<site>`, `door:<file>` (that door
  calls `uncertified`), `feet-behind`; `REVIEW_LOG=1` prints every settle.
