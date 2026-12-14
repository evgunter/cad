# Reviewer scratch for PR 9222 (`conic/axis-nearest`), frozen head 79e62f7fc36

Never merged. Probe sources are not wired into any suite: to run one, copy it
to `crates/<crate>/probes/<name>.rs` and add to that crate's `Cargo.toml`

    [[test]]
    name = "<name>"
    path = "probes/<name>.rs"

then `cargo nextest run -p <crate> --test <name> --no-capture`.

- `probes/geom_review_9222_probe.rs`: `Curve3::equidistant` / `nearest` /
  `distance_within` on and a hair off a circle's axis, `f64` against a thin
  box, a coordinate axis and a tilted one, centres 0 to 1e9, and wide boxes.
- `probes/geom_brep_review_9222_probe.rs`: `place_on_boundary`'s answer and
  record at both lanes over the same points; a tiny circle in the band.
- `probes/geom_brep_review_9222_diff.rs`: one line per case, runs on `main`
  (`388d49aac`) and on the head; `out/diff-main.cases` against
  `out/diff-head.cases` is the differential (8,400 cases each).
- `scripts/mutant.py`, `scripts/run-mutants.sh`: the PR's M1 to M5 and the
  reviewer's X1 to X8 (X9 was applied by hand: every enclosure reads
  equidistant); `out/run-mutants.log` is what each did.
- `scripts/axisprobe.sh`: `die_composed`'s parity row with a print in
  `nearest_on_edge`'s equidistant branch; `out/axisprobe.txt` is the print.
- `scripts/time-rows.sh`, `out/time-rows.log`: one serial round of the two
  parity rows on `main` and on the head.
