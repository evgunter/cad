---
id: a-circle-lane-search-draws-a-hyperbola-section-and-panics-in-its-fixture
kind: issue
title: The circle-lane envelope search draws a cone section that is a hyperbola on some seeds and panics in its fixture
status: closed
closed: 2026-12-09
opened: 2026-11-21
priority: P2
cost: C
---


Found by ONEHOME (2026-11-21) while building the check-1 frame half.
`geom-brep` `pcurve_cache::circle_lane_rows::a_circles_projected_envelope_covers_its_residual`
is a seeded counterexample search, and on some seeds its fixture panics
before it reads anything: `cone_section_circle`
(`crates/geom-brep/src/pcurve_cache/circle_lane_rows.rs:95`) unwraps
`section_circle`, which answers `None` where the drawn plane cuts the
cone in a hyperbola ("the plane cuts the cone in an ellipse"). Two seeds
that do it, on main's code: `CAD_FUZZ_SEED=0xf3b95075cd2e11f0` and
`0xd8ecb7ce953180d3`.

No answer is wrong; the search is red on a draw it should skip or
redraw, so CI goes red on those seeds whatever the code under test does.
The fix is the draw's: take `section_circle`'s `None` as a draw to skip
(or bound the tilt by the half-angle), not a panic.


## The fuzz draw changed under this row's seeds (2026-12-05)

From ONEROUND's system-libm unit (PR 8258). `test_utils::fuzz::Rng::log_uniform`
reads `libm::pow(10, range(libm::log10(lo), libm::log10(hi)))` from that PR
on, where it read std's `powf`/`log10` (the system libm); about one draw in
ten changes in its last bit, so a recorded seed can draw another input than
it did. Each seed this row records was replayed with the row's test on main
at `f7619cccd` (before) and on PR 8258's fix head (after), at the default ε,
1e-6 and 1e-12 (a test that sets its own band reads it at every row), on
glibc 2.39; red/green before → after, and whether the output is the same:

- `a_circles_projected_envelope_covers_its_residual`, `CAD_FUZZ_SEED=0xf3b95075cd2e11f0` (effort 1): default: green → green, 1e-6: red → red, 1e-12: green → green.
- `a_circles_projected_envelope_covers_its_residual`, `CAD_FUZZ_SEED=0xd8ecb7ce953180d3` (effort 1): default: green → green, 1e-6: red → red, 1e-12: green → green.

No seed of this row draws a different input that is red: every red above has the same text on both sides, so its recorded input stands as written.

## Closed

2026-12-09, fixed on main by `6de94a57c6` (2026-11-23, "circle_lane: the
cone arm's drawn tilt stays under π/2 − α"). The fixture's draw in
`a_circles_projected_envelope_covers_its_residual`
(`crates/geom-brep/src/pcurve_cache/circle_lane_rows.rs`, the cone arm,
about line 1136) now caps the tilt at nine tenths of the generators'
`π/2 − α`, so the drawn plane always cuts the nappe in an ellipse and
`cone_section_circle`'s `None` arm is not reached: the draw this row asked
to bound is bounded.

The 2026-12-05 note's 1e-6 reds on this row's two seeds are not this
panic: the cap predates that replay, and the test's 1e-6 red is
`work/green/main-red-eight-slow-rows-red-at-1e-6-on-main-c9cc651d9c.md`'s.
PCERT's `circle-lane-fuzz-draws-a-cone-section-that-is-no-ellipse` is this
row's twin, filed a day earlier on another seed, and is fixed by the same
commit.
