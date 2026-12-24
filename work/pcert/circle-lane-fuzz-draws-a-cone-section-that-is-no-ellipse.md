---
id: circle-lane-fuzz-draws-a-cone-section-that-is-no-ellipse
kind: issue
title: circle_lane_rows' projected-envelope fuzz draws a cone section tilted past the opening and panics in its own fixture
status: closed
opened: 2026-11-20
closed: 2026-12-24
priority: P4
cost: E
---


Found by GERM's conic × quadric door move (2026-11-20), running
geom-brep's `curve_face` and `rows` tests locally on a branch that does
not touch `pcurve_cache`.

`pcurve_cache::circle_lane_rows::a_circles_projected_envelope_covers_its_residual`
(`crates/geom-brep/src/pcurve_cache/circle_lane_rows.rs`) panics at
`CAD_FUZZ_SEED=0xea6d83d1bac4eb9e` (effort 1), in its own fixture, not
in the code under test: chart arm 0 (a cone) hands
`cone_section_circle` a tilt `tau` it drew, and that fixture panics
"the plane cuts the cone in an ellipse" because `section_circle`
returns `None` — the drawn plane is tilted past the cone's opening and
cuts a hyperbola (its own doc: "a wide cone tilted past its opening
cuts a hyperbola, whose minor semi-axis reads NaN"). The draw is
`alpha` log-uniform up to `1.567` with either `cone_tilt_for(..)` or
`range(b.zero(), b.escalate()) / (|h|·tan α)`; near `α → π/2` either can
pass the opening.

Repro:
`CAD_FUZZ_SEED=0xea6d83d1bac4eb9e cargo nextest run -p geom-brep -E 'test(=pcurve_cache::circle_lane_rows::a_circles_projected_envelope_covers_its_residual)'`.

The fix is the draw's: skip (loudly) or redraw a pose whose section is
no ellipse, as `section_circle`'s other callers do, rather than panic.


## The fuzz draw changed under this row's seeds (2026-12-05)

From ONEROUND's system-libm unit (PR 8258). `test_utils::fuzz::Rng::log_uniform`
reads `libm::pow(10, range(libm::log10(lo), libm::log10(hi)))` from that PR
on, where it read std's `powf`/`log10` (the system libm); about one draw in
ten changes in its last bit, so a recorded seed can draw another input than
it did. Each seed this row records was replayed with the row's test on main
at `f7619cccd` (before) and on PR 8258's fix head (after), at the default ε,
1e-6 and 1e-12 (a test that sets its own band reads it at every row), on
glibc 2.39; red/green before → after, and whether the output is the same:

- `a_circles_projected_envelope_covers_its_residual`, `CAD_FUZZ_SEED=0xea6d83d1bac4eb9e` (effort 1): default: green → green, 1e-6: red → red, 1e-12: green → green.

No seed of this row draws a different input that is red: every red above has the same text on both sides, so its recorded input stands as written.

## Closed (2026-12-24, tracker clean-up): fixed

The cone draw in `circle_lane_rows.rs` caps its tilt at nine tenths of
`π/2 − α`, so the section is always an ellipse. The duplicate that carried
the fix is `work/onehome/a-circle-lane-search-draws-a-hyperbola-section-and-panics-in-its-fixture.md`.
