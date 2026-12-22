---
id: a-spline-walls-crossing-arm-is-read-only-where-the-reach-is-an-exact-number-so-a-lofts-finish-parts-the-lanes
kind: issue
title: A spline wall's crossing arm is read only where the reach and the edge's middle are exact numbers, so an unmoved loft's finish parts the box lane from the witness
status: open
opened: 2026-12-22
priority: P1
cost: E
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

**Fix, not built.** The arm is a bound from below, so both can be read outward: the reach at its
bracket's lower end, and the middle at its bracket's middle with the half-width added to the slack,
which `arm_within` already takes. `f64` does not move. A net that has width itself is the other row,
`a-boxed-lofts-finish-reads-no-crease-beside-its-spline-walls-and-leaves-check-4-undecided`.

**Red with it:** a drive over each of the two documents above, asserting one certified leaf.
