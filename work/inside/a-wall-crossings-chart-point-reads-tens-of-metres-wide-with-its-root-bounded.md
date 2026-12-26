---
id: a-wall-crossings-chart-point-reads-tens-of-metres-wide-with-its-root-bounded
kind: issue
title: With a wall crossing's root bounded, the winding about it still reads its chart point tens of metres wide, so side_at_infinity_winding stays undecided on a boxed hole
status: open
opened: 2026-11-24
priority: P2
cost: M
---


Found by `boxfinish/wall-roots` (the unit
`a-holes-finish-climbs-the-ladder-on-eight-pose-disc-decisions-that-end-indeterminate`),
measured on the box-arm-off probe tree with that branch merged in. The
unit's row inferred that the winding's lost angle followed from the
unbounded wall root. It does not.

**Measured, the tour's first drive (1,023 replays).** Before → after the
roots were bounded: `side_at_infinity_winding` undecided 11,212 →
11,536, ladder time 200 → 361 s (the clearance, which no longer climbs,
used to pay for the forms the two share). The undecided reading did not
move (`[-0.0070, 0.0633]` `Trv`, the most common). No crossing parameter
is unbounded any more (the probe's `[m12-t]` print: 0 lines), and yet
15,280 turns still hold an angle of `[-π, π]` `Trv` (23,194 before).
One case, face 3v1 (the wall): `p = ([-67.1, 79.7], [-4.36, 4.36], 0)`
in the wall's chart, so `cross = [-745, 745]` and
`dot = [-5470, 6494]`. The point is tens of metres wide over a box of
0.1 mm with its root a few millimetres wide. Which operation between the
root and `solid_contain::loop_turn`'s chart point widens it is not
traced.

**A small fixture that shows it at `Interval`** (not committed; the
lane's scratch): a plate `[0, 4]² × [0, 1]` with a round hole about
`(2, 2)`, extruded at `Interval` by the extrude door, then
`topo::transform_rigid` by `RigidMotion::rotation(exact_z, 0.3 ± h)`.
At `h = 1e-5` and radius 0.5, `topo::test_support::each_aim` sets both
hole-wall rays aside on `side_at_infinity_winding`, with margin
`[-0.36, 19.8]` after the unit and `[-10.2, 3.4]` on main; every
`h ≤ 3e-6` reads `Side(Out)`. At radius 1.25 mm the wall rays are set
aside on `side_at_infinity_winding`, `curve_face_pose_disc` or
`side_at_infinity_denom` at every `h` from 1e-6 to 3e-5, on main and
after the unit alike.

**Whose width is it.** The ray's start is 0.57 mm by 1.21 mm wide over
a 0.1 mm box (`q = ([-2.06e-3, -1.49e-3], [-1.18e-3, 2.7e-5], 1e-3)`,
measured), and the crossing parameter is bounded and a few millimetres
wide. So the crossing point in space is a few millimetres wide; that is
inferred, since the point itself was not printed. The point the turn
reads in the wall's chart is tens of metres wide. So the start's width,
which belongs to the aim's step and reach, accounts for millimetres of
it, and the rest is the wall chart's own reading. In flight on the
reader's ray is
`the-side-readers-ray-rides-the-body-it-reads-over-a-box` (branch
`boxfinish/fixed-ray`): it makes the aimed ray a fixed place and reads a
planar crossing as the loops' turn along the ray, and it leaves
`wall_crosses_by_turn` on a cylinder wall as it is. This row is where
the wall's own turn is held.

Re-taken with the pose disc's `c` also held (same branch, over
`origin/main` `f21ca495ca`): undecided 12,178, ladder 457 s, and 14,352
`[-π, π]` angles.

- 2026-12-24 — P2, cost M, where it had no band: interval width that leaves a drive's winding undecided. The first step is to trace which operation widens the point.

## Read 2026-12-26 (nothing run)

- Which operation widens the point? Likely the `normalize` in
  `solid_contain::wall_crosses_by_turn`. Its `split` reads the radial part of
  a point and divides it by its own length. The crossing is a few millimetres
  wide, so where the hole's radius is about that size the length's lower
  bound comes near 0 and the quotient is large.
- It enters `image(p)` twice. `e1` is `p`'s own normalized radial, and
  `image(p)` splits `p` again and forms `s.dot(e1) * rho` and
  `s.dot(e2) * rho`, so over a box the two wide vectors multiply.
- By the function's own definition `p`'s image is a constant: height
  difference 0, `ρ = 1`, `s = e1`, so `(1, 0, 0)`. The call is
  `loop_turn(body, face, up, image(p), image)`, which computes it instead.
- Stating `p`'s image as that constant would take the width out of `p` alone.
  The loop's points still read `s.dot(e1)` against the wide `e1`, so whether
  the turn then decides needs the row's small fixture.
