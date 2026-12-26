---
id: a-crease-that-fades-on-an-edge-no-identity-reaches-is-undecided
kind: issue
title: A crease whose faces come within the band on an edge that no identity method reaches is undecided
status: open
opened: 2026-12-25
priority: P1
cost: M
---


**What happens.** A crease is an edge whose faces part past the band
somewhere and lean the other way by no more than ε (C7,
`crates/geom-brep/README.md`). The identity methods read that over the whole
edge (`contact::decide_cover`). An edge that none of them reaches has only its
stations and the turn bound, and the turn bound carries a corner from one
station to the next alone (`WedgeWalk::covers`,
`crates/geom-brep/src/edge_wedge.rs`). So where the faces come within the band
at a station between two corners, nothing proves that they lean no farther
across it, and the edge is undecided (`edge_wedge::faded`): check 4 refuses it
`SliverDihedral` at the wedge's rung.

Such edges are a spline row or an arc rim beside a curved analytic face, and a
line or a spline edge whose face stores no certified image of it
(`the-turn-bound-carries-the-stored-charts-normals-not-the-angle-about-the-edge`).

**What it is not.** No answer is wrong; more is refused than C7 asks. No body
that needs it is known.

**What closes it.** A bound on how fast the margin turns between a corner and
the station within the band, held to ε against the crease's sign. The bound
that `covers` has says how far the normals turn, and that is enough where the
stretch is short.
