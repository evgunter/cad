---
id: a-crease-beside-an-edges-end-splits-off-a-sliver-which-refuses
kind: issue
title: import: an edge whose spline has a crease just inside its end is split into a sliver, and the sliver refuses
status: open
opened: 2026-12-26
priority: P2
cost: M
---

Found by the review of PR 11562. An edge may run along a part of its spline,
and the split at a crease knot (`crates/step-import/src/knot_split.rs`,
`split_edges`) cuts it wherever the knot stands strictly inside the edge. A
crease just inside an end leaves a sliver. `geometry::spline_trim` reads a
vertex within the band of the domain's end as that end; nothing reads a crease
so.

The review slid a crease beside the vertex of a wedge's arc whose spline runs
on past it, 720 files at each ε (`r1562_slide` in
`review/PR-11562/probes.patch`, on `importgate/review-pipe-bends`). What
refuses, with an edge's section listed past the edge:

| ε | refuses | on what | the crease stands from the vertex, in ε_in |
|---|---|---|---|
| 1e-9 | 208 | `Reading::EdgeSection`, a length in the band | up to 1 either way, and 10 inside |
| 1e-9 | 40 | the at-rest gate | 50 to 1,000 one way, 30 the other |
| 1.37e-12 | 208 | `Reading::EdgeSection` | up to 1 either way, and 10 inside |

Before that change PR 11562 newly refused 46 of them at 1e-9 and 115 at
1.37e-12. Which of those are among the rows above was not matched up, and what
the gate refuses in the 40 was not read.

No file of the corpus has such a crease.

## Done when

A crease that the file's band places on an edge's vertex splits nothing, and
each of the 720 files imports or refuses for a reason that names the crease.
