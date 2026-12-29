---
id: a-balls-common-part-with-a-wedge-keeps-its-seam-at-either-pole-by-operand-order
kind: issue
title: ball ∩ wedge keeps the seam's piece at one pole and wedge ∩ ball at the other, so a vertex and an edge change name and place
status: open
opened: 2026-12-29
priority: P2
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
chart needs a seam is seldom what a user picks.
