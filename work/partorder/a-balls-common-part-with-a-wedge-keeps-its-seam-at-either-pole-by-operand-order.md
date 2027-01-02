---
id: a-balls-common-part-with-a-wedge-keeps-its-seam-at-either-pole-by-operand-order
kind: issue
title: ball ∩ wedge keeps the seam's piece at one pole and wedge ∩ ball at the other, so a vertex and an edge change name and place
status: open
opened: 2026-12-29
priority: P1
cost: M
---

Found by the review of PR 12181 (2026-12-29), on main and on that PR alike.

**Witness.** A ball of radius 1 with its poles along y and its seam towards
+z, and a wedge over (x, z) = (0, 0), (0.7079, 0.853), (-0.7079, 0.853), y from
-1.5 to 1.5. Both orders of the common part build with the right volume. The
ball's face needs one piece of the seam to reach the far face's circle. With
the ball first the piece at one pole is kept, with the wedge first the piece
at the other, so one vertex and one edge differ in name and place.

**How often.** 46 of 512 pairs of orders in the review's draw differ in names at
1e-9. Three were looked at, and all three are this. The probes are on the
review branch at `8277ad61c09`, `analysis/review/ball-wedges/`.

`[topo.seams]` (`crates/topo/README.md`) says that no order of members decides
which seams a face keeps. PR 11252 makes that so for walls of cylinders and
cones; a ball stays as it was. P2, since an edge that lies only where the
chart needs a seam is seldom what a user picks. P1 since 2026-12-29, by the BORDERS orchestrator: the names of a
plain part turn on the order.

**Again, by the second review of PR 12263:** a ball of radius 1 bored with radius 0.3 across its poles, met with a wedge
from the axis to x = 0.79998, ±40° (`cut34_tri_xbore` of `review-probes/names-12230/zn_cutins.py 220 3`, at `24f04c32c6a`
on `doors/lists-keep-their-entries-review`). One edge and one vertex get other names. The seam crosses the wedge's far
face at (0.79998, 0.60003, 0) in one order, and that vertex is not in the other.
