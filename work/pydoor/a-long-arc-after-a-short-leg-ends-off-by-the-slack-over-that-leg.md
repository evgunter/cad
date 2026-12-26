---
id: a-long-arc-after-a-short-leg-ends-off-by-the-slack-over-that-leg
kind: issue
title: A sweep past a long arc that leaves a short leg is off by the tolerance times the ratio of their lengths
status: open
opened: 2026-12-26
priority: P2
cost: M
---

A smooth joint is accepted where the two legs' directions differ by no
more than the tolerance over the **shorter** leg's arm (`departure_check`,
`crates/profile/src/path.rs`, which reads it as validation's
`joint_tangency` does). So an arc of ten metres after a leg of a
millimetre may leave it by `ε / 1 mm`, and the arc's own far end is then
carried by that angle.

A sweep turns between the directions that the joints hold a leg to
(`profile::Leg::course`), so what follows such an arc has the right
direction. But the arc itself starts along its joint's direction and not
along its own tangent, and its end is off by half its length times the
angle. Measured at the default ε of 1e-9 and nine tenths of the slack: a
line of 2 m, a line of 1 mm, a `Center` arc of a quarter turn, and ten
metres of line.

| short leg | arc radius | end cap off by |
|---|---|---|
| 1 mm | 10 m | 6.6e-6 m |
| 1 mm | 1 m | 6.6e-7 m |
| 10 mm | 1 m | 6.6e-8 m |
| 100 mm | 1 m | 9.0e-9 m |

The error is one of position and does not grow with what follows. Before
the sweep followed the joints' directions, the same paths ended 2.1e-5,
1.0e-5, 1.0e-6 and 1.0e-7 m off.

Every joint of a sweep is smooth, so the angle has to be turned in
somewhere, and the short leg may be a line, which cannot turn. One way is
to turn it in at the start of the long arc: a first piece of about the
short leg's length on a slightly different radius, and the rest on the
drawn circle. The end is then off by about ε. It costs one more wall per
side of the section there, and a rule for when to split that holds over a
box.
