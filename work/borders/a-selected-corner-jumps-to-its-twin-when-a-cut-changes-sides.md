---
id: a-selected-corner-jumps-to-its-twin-when-a-cut-changes-sides
kind: issue
title: A selected corner moves to another corner in silence when the cut that removed its twin is moved to the other side
status: open
opened: 2026-12-29
priority: P1
cost: H
---

A corner's name says what meets there. Where the same things meet at two places and a later cut removes one, the name is
left on one corner, and a selection of it resolves. Move the cut to the other side, and the same name is on the other corner.

**Measured, 2026-12-29** (two equal rods, radius 0.6, crossed at a right angle, intersected, and a block that cuts one of the
two touch points off and is then moved to cut off the other):

| Rods | Where the selection moves to the other point in silence |
|---|---|
| revolved whole (one wall each) | every pair of turns tried: 0,0; 0,45; 45,45; 30,70 (degrees, each rod about its own axis) |
| extruded from a circle (two walls each) | 0,90; 90,0 and 90,90, with a block whose face is off the middle; at none of five other pairs |

**How often on everyday parts**, counted at `b73299c1a8c` on 38 (cross-drilled shafts and tubes, keyways, flats, plates with pockets and holes,
bosses, brackets, notched blocks, rods crossing), each built with its rods extruded and with them revolved. For each corner,
the features that its name cites were combined alone, uncut, and the places where the very same name stands were counted:

| Rods | Corners | Name fits a place that was cut away | Tied already | Not read |
|---|---|---|---|---|
| extruded | 576 | 2, in 1 part | 4 | 8 |
| revolved | 468 | 6, in 2 parts | 16 | 9 |

All eight are on a shaft with a cross hole that is cut through that hole, and then cut again so that one side or end goes.
Left out: fillets, chamfers, shells, balls, cones, rings, spline walls, patterns, splits. More are likely on rings and spline
walls, which one line can enter twice.

**What the build needs.** The naming code is given each member's body as it enters the operation, already cut. A member that
was cut before can so hide the other place: `(A - block) ∩ B`. Asking the cited things as they were made needs the
evaluator to hand over the makers' bodies and placements. By reading only: where a stored reference is resolved, the
whole evaluation is at hand.

**Order.** Lands with `a-corner-whose-twin-was-cut-away-has-no-short-way-to-be-selected`, or after it.

## Done when

In both recipes, `(A ∩ B) - block` and `(A - block) ∩ B`, a selection of the corner that is left refuses `Ambiguous` and says
that the other place was cut away; a read of one half of a split resolves; and no selection moves when the block does.
