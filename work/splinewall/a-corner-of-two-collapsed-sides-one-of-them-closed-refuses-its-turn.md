---
id: a-corner-of-two-collapsed-sides-one-of-them-closed-refuses-its-turn
kind: issue
title: A joint round the corner of a net's two collapsed sides, one along a channel the net closes, refuses ClosedSide
status: open
opened: 2026-12-26
priority: P3
cost: M
refs: [a-closed-collapsed-side-has-no-turn-or-side-reading]
---

By reading. `decide_joint_by` (`crates/topo/src/pcurves/decision.rs`) reads a
joint's turn along one collapsed side. Where a joint runs round the corner of
two, and the net closes the channel along one of them, it refuses
`SingularMiss::ClosedSide`. No operation is known to build such a net: its
other collapsed side is a meridian, and the net closes on it, so the wall is a
line there. An import could state one.

P3: a typed refusal that nothing met.
