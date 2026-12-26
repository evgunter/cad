---
id: a-split-refuses-where-a-face-within-the-band-of-the-plane-turns-a-corner-on-it
kind: issue
title: A split refuses on ConsecutiveOnSectors where a face that leans through its plane within the band has a corner there, though the body is legal and a cut makes the same half
status: open
opened: 2026-12-26
priority: P1
cost: M
refs: [a-face-hinged-on-the-plane-along-a-side-refuses-on-consecutive-on-sectors]
---

Found by the TOPO lane of `topo/near-parallel-join` on 2026-12-26 (PR 11488), beside a join that took a corner away. It is not that join: the split refuses before it reaches one, with the join mended or not.

**The body.** A slab whose top leans 0.3 eps per unit of x, from z = -1, x from -50, united with a wall [.., 2] x [0, 1] x [-1, 1]. The slab ends in a point: the two meet along (1, 0), P, (1, 1), with P at (1.5, 0.5). The top crosses z = 0 at x = 0 and stands 15 eps under it at the far end, so it is a plane of its own.

**The split by z = 0** refuses, `Reduce(ConsecutiveOnSectors)` at P. The two edges that leave P along the leaning top have both ends within eps of the plane, so both read On, and the top's sector lies between them.

- The same with P at (1.3, 0.5) and at (0.5, 0.5), with a slab 200 long, with a square post inside the slab, and at eps 1e-6, 1e-9 and 1.37e-12.
- **With a straight end** (P on the line from (1, 0) to (1, 1)) the split builds.
- **The Boolean builds the lower half**: the body less the wall's top half, at 11 vertices and its right volume (`two_long_tops_beside_a_wall::a_corner_between_two_near_parallel_tops_stays`, topo).

The row in `refs` has the same refusal at a vertex in the middle of a straight side, on a body that the plane touches and does not cut, or cuts by a wedge. Whether one reading mends both is not looked into.

P1: a legal body that a verb refuses, and only where a face lies within the band of the split's plane beside a corner.
