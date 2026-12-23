# Review of PR 9980 at ae2d3b0f4 — reviewer one, working notes

- `crates/geom-core/src/sym/read_review9980_rows.rs`: door probes (run:
  `cargo test -p geom-core --lib review9980 -- --nocapture`).
- `pr10148-crates.patch`: PR 10148's `crates/` diff against its merge base
  with main; applied to the frozen head in a scratch tree, with
  `curve_face/stretch.rs` taken whole from that branch (it conflicts, since
  the branch's main is later than the head's).
- `scratch-tree-switches-and-pocket-probe.patch`: on top of that, runtime
  switches `REV9980=1..5` (planted faults) and a claim-6 probe row.
