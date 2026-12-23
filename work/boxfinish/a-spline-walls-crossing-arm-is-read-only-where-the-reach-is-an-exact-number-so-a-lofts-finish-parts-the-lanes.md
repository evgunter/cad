---
id: a-spline-walls-crossing-arm-is-read-only-where-the-reach-is-an-exact-number-so-a-lofts-finish-parts-the-lanes
kind: issue
title: A spline wall's crossing arm is read only where the reach and the edge's middle are exact numbers, so an unmoved loft's finish parts the box lane from the witness
status: closed
opened: 2026-12-22
priority: P1
cost: E
branch: boxfinish/contact-crossing-splits-the-lanes
pr: 9839
closed: 2026-12-23
---

Found by the switch's deletion (`delete-the-box-scalar-sweep-leaf-switch`), which it blocks. Measured at
`71d8215900` against main `070c2daef1`, default ε, a box of `±ε/16`.

**What stops certifying.** A straight loft of a `2 × 1` m rectangle, 1 m up, with nothing of its own moving:
beside a block whose height is boxed, or placed once with its turn boxed. Main certifies each in one
leaf. The deletion refuses each: `Parted` at the loft's node, at check 419. The loft's finish now
runs at its node, and the two lanes log it differently.

**Trace.** Neither record holds an escalation. They first differ at entry 1797: `contact_crossing`
Positive at `f64`, `contact_touch` Positive in the box lane, 12 of the loft's 20 contact readings. Plain
`Interval` with no box parts there too.
- Earlier in the same node the same kind of edge is read at a reach of exactly 1, in the box lane:
  `contact_touch` `[1, 1]`, then `contact_crossing` `[1, 1]`, decided.
- In the finish the reach is √2, `[1.414213562373095, 1.4142135623730954]`. `contact_touch` is decided
  not a touch, and no `contact_crossing` is asked: every piece is halved to the cover's limit and the
  edge is left undecided, which `contact::record` logs as the touch.

**Cause (read).** A crossing is not asked where its arm is `None` (`contact::classify`). The arm is
`curvature_arm::chart_arm_over`, which hands `ChartArmCells::arm_within` the reach and the carrier's middle
through `certified_chart_arm_cells`' `point` (`geom-brep/src/certify.rs`): the number where the bracket is
one number, NaN otherwise. A reach one rounding wide is therefore poison, and no arm is read.

**Built.** `ChartArmCells::arm_outward` reads a point and a reach from their brackets: the point's
box at its middle, its half-diagonal added to the slack, and the reach walked to its upper end, the
radius read there cut at its lower one. The arm is the largest radius within the reach that the
curvature bound allows, so it only grows with the reach, and the lower end bounds every member's.
The edge's reader (`chart_arm_over`) and the lane's
arm at a point (`NurbsLane::chart_arm`: a seam's lower arm, a pierce's lever, a bound's side) both go
through it. One number's bracket is that number, so `f64` reads what it read.

- **A crease between the reach's two ends refuses**, as it does for a member that long: a box is
  answered only where every member is. PR 9839's review found the lanes parting where the box answered
  such a crease and the witness, its reach past it, did not. The other way round stays as main has it:
  where the witness's reach ends short of the crease and the box's takes it in, the witness logs the
  crossing and the box the touch, with no escalation, and the leaf does not certify. The touch logged
  for an edge nobody decided is its own row, filed and scheduled by PR 9843:
  `an-undecided-contact-piece-is-logged-as-a-decided-touch-so-an-unread-crease-passes-in-silence`.
- **It also closes** ENCL's
  `an-interval-pierce-of-a-spline-face-reads-its-arm-over-a-reach-that-is-no-point`, whose text had the
  direction the other way (the reach's upper end): a flat chart's arm is its reach, so the upper end
  would answer longer than a member's.
- **Not here:** a net that has width itself
  (`a-boxed-lofts-finish-reads-no-crease-beside-its-spline-walls-and-leaves-check-4-undecided`). What the
  arm owes `lever-arms-read-as-f64-bounds-still-enter-lever-t` is unchanged: it still enters `T` as an
  `f64` bound.

## Closed

2026-12-23, PR 9839. One review and a delta on the merged head, no MAJOR. On the switch deletion's
tree all three straight lofts (`loft_placed`, `loft_other`, `loft_other_union`) certify in one leaf.
Three rows the delta asks for (an infinite upper end with a crease, a reach whose lower end is not
positive, a crease exactly on the upper end) ride on PR 9843, which stacks on this one.
