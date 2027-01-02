# A ball with two touching flats, at the public doors

The probes behind
`work/oneround/a-valid-solid-with-an-exactly-tangent-junction-on-a-sphere-is-neither-built-nor-imported.md`,
run on PR 9032's merge base `71ff35a37c` and head `130d7e84d1`
(2026-12-18), and again on the PR's third fix pass (2026-12-19) with the
same results: the Boolean's three refusals and margins, the controls'
volumes and triangle counts, and all 36 import files refused on the
tangent junction, now ending on reshaping the corner. Neither is built by any target; each was run by copying it
into place.

- `rv0_import.rs`: copy to `crates/pncad/examples/`, then
  `cargo run -p pncad --example rv0_import` (all 36 files) or
  `-- one` (one file's whole message). It writes the STEP file for the
  ball, imports it, and tessellates what imports.
- `rv0_boolean.rs`: copy to `crates/editor-core/tests/` and add
  `#[path = "rv0_boolean.rs"] mod rv0_boolean;` to that directory's
  `all.rs`, then
  `cargo nextest run -p editor-core --no-capture -E 'test(rv0_tangent_flats)'`.
  It builds the ball as the unit ball less two bricks, with controls
  moving one plane 1e-3 off the tangent line, and reads each result's
  tier 3, mass properties and tessellation.
