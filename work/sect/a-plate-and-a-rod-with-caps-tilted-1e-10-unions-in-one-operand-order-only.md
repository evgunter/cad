---
id: a-plate-and-a-rod-with-caps-tilted-1e-10-unions-in-one-operand-order-only
kind: issue
title: a plate and a rod whose caps are tilted 1e-10 rad union in one operand order and refuse in the other
status: open
opened: 2026-12-14
priority: P2
cost: M
---

Found by the review of PR 9275 (BAND), the reviewer's probe `rv_p2_plate_tilted`, uncommitted. It is the same on main.

**What.** A plate `rect(-500, -1, 500, 0)` extruded 1, its sketch plane turned 1e-10 (and 3e-10) rad about the y axis, and a unit rod about `(0, 1)` extruded 1 along z. `topo::union(plate, rod)` refuses, and `topo::union(rod, plate)` builds a body with one line contact and four z caps on four stored planes. At 1e-12 both orders build; on a plate 2 wide both orders build at every tilt up to 3e-10. The operand order of a union should not decide whether it builds.
