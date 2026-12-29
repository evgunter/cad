---
id: a-slot-narrower-than-two-walls-refuses-a-shell
kind: issue
title: A slot narrower than two walls refuses a shell, as if its air were material
status: closed
opened: 2026-12-29
closed: 2026-12-29
priority: P1
cost: E
pr: 12256
branch: shell/a-slots-air-is-no-wall
---

A block of 60 by 40 by 30 mm with a groove across its top, 20 mm deep, does not
shell at 2 mm where the groove is 4 mm wide or less, and nor does it with a
closed slot of that width. At 4.1 mm both shell. So an ordinary part with a
narrow groove refuses, and no face need be opened. The words are untrue as well:
"two faces face each other across 0.003 m of material and the walls between them
need 0.004 m". What is between the two faces is air, and their walls go away
from each other.

*Why.* `wall_clearance` (`crates/topo/src/shell.rs`) asks of two flat faces with
opposite outward normals how far apart their planes are, and takes that
distance without its sign (`geom::plane_offset(..).abs()`). With the sign it says
which it is: the other face's plane is on the inner side of this one where
material is between them, and on the outer side across a slot.

*A way.* The signed distance, along one face's outward normal: at or past zero
on the outer side by more than the drift the pair cannot cross, since both walls
move apart. A pair that is on neither side for certain is read as today. Two
faces on the far sides of a slot can still have material between their
footprints grown by `t`, as in a staircase, so the reading is by the planes
alone, and the two walls' moved planes only part further.

Found on PR 11528 at a slot through a pocket's floor. Main refuses the same.

*Closed so.* Two walls clear where the whole of one face is outside the other's
plane, which needs no drift, so a slot whose sides lean clears as well, however
its planes' frames are stated. Where such a pair is passed, every solid of the
body with a round wall is asked for its cavity at every scalar: the false
refusal had stood in front of round walls that cross, as a flat round void's
rim beside a rod's wall.
