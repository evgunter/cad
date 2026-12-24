---
id: main-red-the-cone-cavitys-cap-and-cone-refuse-at-a-departure-across-their-hyperbola-as-built
kind: issue
title: Main red (slow set) at 917cf7232: the cone cavity's cap and cone, as built, refuse at the Departure arm across their hyperbola in both cavity-cap rows
status: closed
opened: 2026-12-06
closed: 2026-12-24
---

## Finding

Found by EMBED's `embed/framed-support` lane on 2026-12-06 while running
the sweep's embedding rows on its head and on clean main `917cf7232`
(gate profile: opt-level 1, LTO off, ε unset). Both rows fail with the
same message on main and on the branch, so the branch's change is not
the cause:

1. `a_cone_cavitys_cap_holds_across_its_hyperbola::the_three_quarter_frustums_cavity_cap_and_cone_hold_across_their_hyperbola`
   (`crates/sweep/tests/a_cone_cavitys_cap_holds_across_its_hyperbola.rs`, line 239):
   "the frustum as built: the cap FaceKey(9v1) and the cone FaceKey(6v1)
   across their hyperbola", left `Refused(Uncertified { a: FaceKey(9v1),
   b: FaceKey(6v1), shared: Edge(EdgeKey(17v1)), arm: Departure })`, right
   `Embedded`.
2. `a_cone_cavitys_cap_holds_across_its_hyperbola::the_wedges_cavity_cap_and_cone_hold_across_their_hyperbola`
   (same line): "the wedge as built: the cap FaceKey(7v1) and the cone
   FaceKey(9v1) across their hyperbola", left `Refused(Uncertified {
   a: FaceKey(7v1), b: FaceKey(9v1), shared: Edge(EdgeKey(12v1)), arm:
   Departure })`, right `Embedded`.

The file's third row (the whole hollows at the depth budget) passes.
Neither `work/shell/a-cone-wedge-does-not-hollow-at-interval.md` nor
`work/embedwalk/the-walk-drops-no-cell-of-a-cylinder-or-cone-face-a-spline-edge-bounds.md`,
which cite this file, names these two rows' refusal.

Not traced: the merge that turned them red. Both rows are in the slow
set, so the PR gate does not run them.

Reproduction: `cargo nextest run -p sweep -E 'test(/^a_cone_cavitys_cap_holds_across_its_hyperbola::/)'`.

## Closed (2026-12-24, tracker clean-up): fixed

`234d2db0d` (2026-12-23) drops a crossing read in band where it stands off the leg, and with it the file's rows hold: `the_hollows_hold_whole` asserts the whole hollows `Embedded`, caps and cones included. Not re-run here.
