---
id: a-donut-less-a-rod-and-their-meet-miss-the-donuts-volume-at-one-fuzz-seed
kind: issue
title: A donut less a rod and their intersection do not add up to the donut's volume at fuzz seed 0x5759ba63eb5bbbcd, ε 1e-6
status: closed
opened: 2026-12-07
priority: P1
cost: M
closed: 2026-12-22
branch: orbit/donut-less-rod-volume
pr: 9758
---


Found by HELDRECORDS' `heldrecords/split-records` measurement (hosted
`probe.yml`, sweep, slow set on, ε 1e-6, 2026-12-07), as a verdict that
moved between two runs only because the fuzz draws a new seed each run.

## What

`crates/sweep/tests/germ_torus_rods.rs`
`random_rods_through_the_tube_never_answer_a_wrong_body` fails at

    CAD_TOLERANCE_EPS=1e-6 CAD_FUZZ_SEED=0x5759ba63eb5bbbcd CAD_FUZZ_EFFORT=1

on rod 15 (`p (0.04544845412948217, 0.01363928157030665, -1.7202131141998964)`,
`d (0.2143446857506935, -0.9762181402523347, -0.032473040090351006)`,
`w 0.021953447735319064`), with the identity
`vol(A ∖ B) + vol(A ∩ B) = vol(A)` missed by more than `1e-8 · vol(A)`.
Both volumes were met, so the fuzz held the pair to the identity.

Reproduced locally on main at `c6519ad01` and on the branch's head alike
(the failure text is identical; the branch changes only the split, which
no Boolean enters). Not measured: which of the two bodies is off, and by
how much.

## Owed

Read the two bodies at that rod against an independent volume (the
donut is a solid of revolution, the rod a prism): a wrong body is a
refusal owed; a right body measured wrong is the volume lane's. Pin the
seed as a deterministic row beside the fix (discipline §8).

## Closed

Closed 2026-12-22 by ORBIT's cross-program sitting: a right body
measured wrong, fixed by the volume lane before this sitting (PR 9529,
NEARPOINT's `a-face-is-read-closed-through-its-carriers-and-stored-vertex-points`,
merged 2026-12-19). This branch pins the pose.

- **It no longer reproduces.** On main at `a4cb221b4` the fuzz passes at
  the row's seed, ε and EFFORT (48 bodies, every one held past tier 3).
- **Which body was off.** At the row's pose, read against volumes taken
  apart from the kernel (the donut's `2π²Rr²`, the rod's `8w²`, and the
  rod's chord through the tube integrated over its square by
  Gauss–Legendre, which agrees with itself to 1e-19 at 16, 32 and 64
  points): at `c6519ad01`, `A ∩ B` read 4.11257726e-4 against
  4.11258808e-4 (inside its pad of 2.6e-8), and `A ∖ B` read
  9.869193014597 against 9.869193142281, 1.28e-7 short with a pad of
  2.76e-8. Face by face, `A ∖ B`'s holed torus face carried it: its
  flux term moved by 4.09e-7 between `c6519ad01` and main, five times
  its own pad, while its four walls moved by 2.4e-8 together.
- **Why.** Before PR 9529 a face's measure walked its carriers alone, so
  each in-band gap between one edge's carrier end and the next added a
  sliver levered from the point the shell is read about (that PR's
  "Before"); the miss sat on `A ∖ B`'s holed torus face, whose loops
  are the marched sections. PR 9529 closes every loop through its
  vertices' stored points.
- **Bisected.** `git bisect --first-parent` over `c6519ad01..a4cb221b4`
  on the identity at this pose: the first merge it holds at is
  `361a5282048` (PR 9529). Before it the miss is −1.2877e-7 at every
  step tried; from it, 7.1e-15.
- **Today.** On main every body holds the independent volume to
  8.5e-10 at ε 1e-6 (pads 2.6e-8) and 5.4e-13 at 1e-9 (pads 1.2e-11),
  the same amount in all three: the march's band, shared by the cut
  faces, so `A ∖ B` and `A ∩ B` sum to the donut to 7e-15.

**The pin**:
`crates/sweep/tests/a_rod_down_the_donuts_tube_answers_its_chord_integral.rs`
`a_rod_down_the_tubes_inner_side_answers_each_volume_its_chord_integral_does`
(slow set) holds each body against its independent volume within its
pad plus `ε` times the cut's area, and the identity within the two
pads. It is red at `27b5f66de`, the commit before PR 9529, on `A ∖ B`.
It runs from ε 1e-10 up: at 1e-12 the operations ran over 44 minutes in
a dev build, filed as SECTTORUS'
`a-rod-through-a-donuts-tube-marches-for-most-of-an-hour-at-1e-12`.

**The sweep.** The class is a volume reader that reads a loop through
its carriers' ends without closing it through the stored vertex points.
Every `traversal_ends`, `traversal_start`, `p0`/`p1` and
`closure_vector_area` reader in `crates/geom-brep/src/props/` and
`crates/topo/src/props*` was read:

- `loop_area.rs` (`loop_vector_area`, `closure_vector_area`) and
  `topo/src/props.rs` `closure_path`: the closure itself.
- `topo/src/props/quad_lane.rs`'s chart term (the rational and spiric
  arms, and every other edge through `loop_vector_area`) and its
  `plane_cap`: closed.
- `curved.rs`'s `traversal_ends` sites (the cylinder's, cone's, torus's
  and sheet's turns and joints, `cone_loop_winding`,
  `require_apex_lobes`, `sphere_loop_uncusped`, `sheet_apex_jumps`, and
  the gap premises `cone_loops` and `require_rim_only_closed`): winding,
  turn and premise reads that decide a loop's shape and move no value.
- `curved.rs`'s `p0`/`p1` sites: one edge's own terms (length, levels,
  arms), not a loop's closure.
- `props/mod.rs` `loops_anchor`'s fallback to `traversal_start`: only a
  hand-built loop with no vertex table, every one a test.

What the pattern cannot match: a lane that reads its region through a
trim polygon or pcurve sampled from the carriers rather than through
`LoopEdge`. At this pose the identity, which only a consistent read of
the holed torus face and its caps can hold, now holds to 7e-15; other
kinds rest on PR 9529's own census. The torus lever residue is
NEARPOINT's open `a-torus-face-sums-its-flux-about-the-torus-centre`.

