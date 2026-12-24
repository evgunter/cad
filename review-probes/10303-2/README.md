# Review probes for PR 10303 (reviewer lane 2)

Frozen head `aea6679b8626bdf551cbf6aaed7d869889ed85f7`, merge base `76132d27b`.

- `e2e_common.rs`, `e2e.rs`: booleans through the public API (balls, rods,
  cones, tori; both operand orders; nested; moved), each result measured,
  meshed, exported to STEP and imported again. Installed in both trees as
  `crates/step-import/tests/probe10303/` with a `[[test]] probe10303` entry,
  built with `CARGO_PROFILE_DEV_OPT_LEVEL=1`.
- `views.rs`: a loop's views against its base opening at an enclosure scalar,
  and the run-back of each carrier kind (`[[test]] probe10303b`, head only).
- `planted-faults-and-probe-row.patch`: the local edits to the head tree: the
  planted faults behind `MUT=<n>` (`geom_brep::review_mutant`), the probe
  targets, and one probe row appended to `analytic_rung3_certificate.rs`.
- `logs/`: what the runs printed.
