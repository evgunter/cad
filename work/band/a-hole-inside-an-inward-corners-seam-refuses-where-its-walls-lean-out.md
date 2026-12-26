---
id: a-hole-inside-an-inward-corners-seam-refuses-where-its-walls-lean-out
kind: issue
title: "blend: a hole beside a corner that points in refuses, though the blend stops short of it, where the walls lean outward"
status: open
opened: 2026-12-26
priority: P1
cost: M
refs: [a-rounded-rim-builds-over-a-hole-beside-a-turn]
---

Two straight edges of a flat face turn at a corner that points in, and the two
walls lean outward, so the solid grows with depth. Both edges are filleted or
chamfered. What the two bands take narrows toward the third edge, and a hole
that ends beside it, clear of both, refuses `FaceClearance`. It built on main
until each band's reach ran to its edge's own end.

**The witness** (the review of PR 11308): the solid `y > -0.6 t` or
`x < 0.6 t` at depth `t`, both edges of its inward corner chamfered at 0.3, a
blind hole 0.003 across at (0.0938, -0.0183) that ends at depth 0.2001. It
stands 0.017 clear, and is kept whole in the finished mesh of a build. At a
lean of 0.3 the same happens 0.009 clear.

**The cause.** The band's reach goes square to its edge's own end
(`reach::straight_reach`). With walls that lean out, the bands' seam comes
back over the edge as it goes down, and what stands inside it stays.

**What would close it**: near the vertex the band is also bounded by the other
band, short of whose side everything there goes.

## Read 2026-12-26 (nothing run)

Where the bound would go: `reach::straight_reach` walks the faces at each end,
and at a turn whose edge leaves on the wall's far side (`past`) it skips the
wall and `continue`s. That is before the arm that adds the mitre's plane to
`caps`, which is only for a corner that points out (`points_out`) with no
overrun. So at an inward corner a straight band gets neither the wall nor the
mitre's plane, only its window's end square to the edge. The plane's inputs
(`t.meet.crossing`, `t.foot`) are on the turn there too.
