---
id: an-answer-about-two-rims-rests-on-which-face-comes-first
kind: issue
title: The glue door answers 226 of 4,160 drawn pairs on a shared rim by the order the two parts are named in
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found and measured by PR 10838's review at `6b71a57559`: 226 of 4,160 poses of two bodies
on one rim answer one way as (A, B) and another as (B, A) at the glue door, down from 327
on main before that PR. Both answers are typed, and no op that builds is known to differ.

**The poses:** branch `review/rim-cuts-order`, `probe/rim-cuts-order/door_by_pose.rs`, one
line a pose with the door in both orders, `ZZ_PART` and `ZZ_N` picking the draws;
`compare.py` beside it compares two runs.

**Read, not traced.** `rim_wedge::shared_rim` (`crates/topo/src/rim_wedge.rs`) returns the
first operand's circle, and the pieces' midpoints and the rim's own readings are taken on
it. The other's stands off it by up to the zero.
`a-ring-and-peg-with-no-junction-refuse-by-two-names-in-the-two-orders` may be one of these.

**Done when** the door's answer on a pair rests on no order of theirs, with a drawn row
that says so.
