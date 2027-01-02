---
id: a-groove-inside-a-ring-parted-after-it-refuses-ring-inside-ring
kind: issue
title: A cut with a groove inside a V-ring refuses ResultInvalid RingInsideRing where the groove is parted after the ring, by a record that names the wrong half
status: closed
opened: 2026-12-27
closed: 2026-12-27
pr: 11874
priority: P0
cost: M
---

**Found** by the comparison for a closed edge that divides a face with rings
(`a-closed-rider-in-a-face-with-rings-keeps-its-zero-area-ring`). `f64`, default ε.

**The least document.** A plate `[0, 4]² × [0, 1]` with the square hole
(0.2, 0.2) to (0.6, 0.6), less two tools in one:

- a V-ring from below: the triangle over (radius, height) (1.2, 1), (1.05, -0.5),
  (1.35, -0.5), revolved about the upright line through (2, 2);
- a V-groove inside it: the triangle over (y, z) (2.6, 1), (2.7, -0.5), (2.5, -0.5), from
  x = 1.8 to 2.2.

Both tips lie in the plate's top. It refuses `ResultInvalid { RingInsideRing }` in 3 of
the 6 turns of the join's list (by 1, 2 and 4) and builds the right body, two solids,
in the others, the list's own order among them. With no hole main refuses the same 3 in
the same words. In all, 36 turns of 12 documents with the groove and a hole or two.

**Main built these 36, wrongly**: one solid, the plate and the disc inside the ring joined
along the circle where they only touch. Counted from the drawing by a flood fill of
its level sections, the answer is two in each. The circle did not divide a face with a
ring, and so the groove's slit could go to no wrong half.

**The cause**: the circle, parted first, divides the top, and the one half keeps the
face's key. The groove's record still names the key, so its slit is made a ring of the
half outside, inside the circle. PR 11874 carries the records over each parting: on its
head merged with this cure all 36 build two solids, at main's volume. This closes
with it.

**With more holes the same record refuses `EdgeInFace { Unrecorded }`** (the review of PR 11920):
31 turns of its drawn plates, a ring with a groove inside it and three holes among them, 29 of
which main built one solid short. On PR 11874's head merged with this cure all 31 build,
as do its 93 `RingInsideRing` turns.

**Done when** the least document builds two solids in every turn, with a row.

## Closed (2026-12-27)

The records are carried over each parting before the next edge is read (`slit::over_parting`),
so the groove's names the half that it lies in. The least document builds two solids in every
turn: `a_closed_rider_lying_in_a_face::a_closed_rim_parted_second_divides_its_face`.
