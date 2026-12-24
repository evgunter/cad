---
id: main-red-the-forced-ladder-counts-roots-on-an-extreme-in-the-zero-band-on-one-seed
kind: issue
title: main-red: the forced conic ladder certifies a count on an extreme in the zero band, on one fuzz seed
status: closed
opened: 2026-12-23
closed: 2026-12-24
priority: P2
cost: E
---


`curve_face::conic_quadric::ladder_lane_fuzz::the_forced_ladder_contradicts_no_oracle`
(`crates/geom-brep/src/curve_face/conic_quadric/ladder_lane_fuzz.rs`) fails
at `CAD_FUZZ_SEED=0xbb307e163943d1c7`, effort 1, on main at `b5a964706`:

    a circle near square to a wall, ε 1e-12: a count on an extreme in the zero band:
      Ok(Ok(Certified(Found { count: 4, roots: [-0.55664, 0.92787, 2.58495, -2.21369, ..] })))
      truth: 4 roots [0.92792, 2.58494, 4.06951, 5.72653], depth 5.380e-11,
      residual depth 5.380e-11, sampled 1.421e-14 to 6.393e-11

A circle of radius 61.2 m, tilted `2e-6` off square to a cylinder of the
same radius to `5.4e-11` m. The certified count agrees with the oracle's,
and what the row refuses is a definite count where an extreme reads in the
zero band. Whether the ladder may count there, or the oracle's reading of
the extreme is the coarser one, was not looked at.

Replay: `CAD_FUZZ_SEED=0xbb307e163943d1c7 cargo nextest run -p geom-brep --lib -E 'test(the_forced_ladder_contradicts_no_oracle)'`.
The seed was drawn by a run of SCALAR's PR 10086, which changes nothing in
`curve_face`.

**A second seed**, `CAD_FUZZ_SEED=0x81d7d7ad35c2664d CAD_FUZZ_EFFORT=1`, red on
main at `f173a0cc21c`: "a certified answer that the oracle contradicts" at
ε 1e-12 (the review of PR 10148, 2026-12-23). Whether it is the same kind of
pose was not looked at.

## Closed (2026-12-24, tracker clean-up): merged into `the-forced-ladder-fuzz-row-is-red-at-seed-0x7d7430277ef8ff75`

The same fuzz row, and the same refusal at the first seed (a count on an extreme in the zero band). Both seeds are carried there.
