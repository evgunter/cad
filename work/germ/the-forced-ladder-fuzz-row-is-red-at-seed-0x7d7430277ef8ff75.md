---
id: the-forced-ladder-fuzz-row-is-red-at-seed-0x7d7430277ef8ff75
kind: issue
title: the_forced_ladder_contradicts_no_oracle is red at three seeds: a count on an extreme in the zero band, and one certified answer the oracle contradicts
status: open
opened: 2026-12-23
priority: P2
cost: M
---


## Finding

Found by the ONEROUND delta review of PR 9825 (`review/PR-9825/delta-2.md`,
n5, on `oneround/review-main-reds-aeff7ab9`).

`geom-brep` `curve_face::conic_quadric::ladder_lane_fuzz::the_forced_ladder_contradicts_no_oracle`
(`crates/geom-brep/src/curve_face/conic_quadric/ladder_lane_fuzz.rs:233`)
failed in 2 of about 190 runs with varying seeds. Seed
`0x7d7430277ef8ff75` fails it on PR 9825's head and alike with main's
walk of an end run switched in, so it is main's, not that PR's: "a count
on an extreme in the zero band", radius 80.2, at ε 1e-12. No item named
it.

## Reproduce

`CAD_TOLERANCE_EPS=1e-12 CAD_FUZZ_SEED=0x7d7430277ef8ff75 cargo nextest run --profile ci -p geom-brep -E 'test(the_forced_ladder_contradicts_no_oracle)'`

## Merged from `main-red-the-forced-ladder-counts-roots-on-an-extreme-in-the-zero-band-on-one-seed` (2026-12-24, tracker clean-up)

Two more seeds of the same test, each with `CAD_FUZZ_EFFORT=1`:

- `CAD_FUZZ_SEED=0xbb307e163943d1c7`, red on main at `b5a964706`:

      a circle near square to a wall, ε 1e-12: a count on an extreme in the zero band:
        Ok(Ok(Certified(Found { count: 4, roots: [-0.55664, 0.92787, 2.58495, -2.21369, ..] })))
        truth: 4 roots [0.92792, 2.58494, 4.06951, 5.72653], depth 5.380e-11,
        residual depth 5.380e-11, sampled 1.421e-14 to 6.393e-11

  A circle of radius 61.2 m, tilted `2e-6` off square to a cylinder of the same radius to `5.4e-11` m. The certified count agrees with the oracle's; what the row refuses is a definite count where an extreme reads in the zero band. Whether the ladder may count there, or the oracle's reading of the extreme is the coarser one, was not looked at.
- `CAD_FUZZ_SEED=0x81d7d7ad35c2664d`, red on main at `f173a0cc21c`: "a certified answer that the oracle contradicts" at ε 1e-12 (the review of PR 10148). Whether it is the same kind of pose was not looked at. This one reads as a wrong answer, so look at it first.

Replay: `CAD_FUZZ_SEED=<seed> CAD_FUZZ_EFFORT=1 cargo nextest run -p geom-brep --lib -E 'test(the_forced_ladder_contradicts_no_oracle)'`.
