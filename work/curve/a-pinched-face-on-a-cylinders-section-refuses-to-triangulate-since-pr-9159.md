---
id: a-pinched-face-on-a-cylinders-section-refuses-to-triangulate-since-pr-9159
kind: issue
title: A pinched face on a cylinder's section refuses to triangulate at 1e-9 and the least eps, since CONIC's PR 9159
status: open
opened: 2027-01-02
priority: P2
cost: M
---


`sweep::all pinch_faces_tessellate::a_face_through_two_vertices_on_one_point_tessellates`
(`crates/sweep/tests/pinch_faces_tessellate.rs`, slow set) has been red at 1e-9
and the least ε since **CONIC PR 9159** ("an arc-held ellipse's parameter is zero
at its anchor at any phase; the cylinder's section is held on its arc", merge
`93632ed8468`, 2026-12-14). CONIC has since merged into CURVE, so the row is
CURVE's. Bisected by GREEN over main's first-parent merges from `235f45130d3`
(2026-12-08, passes) to `a4cb221b49e` (2026-12-22, fails), in release at 1e-9: the
merge before it (`59008adcae3`) passes and the merge fails. Main of 2027-01-02
reads, at 1e-9 and 1.37e-12:

```
Lbot cyl fib4 psi=0.9 seam cp S: tessellate refuses: Triangulation { face: FaceKey(9v5) }
```

At 1e-6 the row passes (that pose is pinned to the subtraction's own escalation
there). The op builds, a face passes two vertices at one point as the row wants,
and the mesher refuses to triangulate it. EMBEDGATE's
`a-point-a-face-passes-twice-with-one-pass-along-the-shared-edge-is-read-at-no-depth`
records the same pose refused earlier, at the finish gate, on its branch.
`work/green/platform-dependent-test-pins-from-std-transcendentals-in-fixtures.md`
notes that a one-ulp nudge of the fixture's arcs once flipped this pose, so the face
may sit at the edge of what the mesher reads; that is not shown.

GREEN (lane C, round 19) pinned the row at 1e-9 and the least ε on that refusal.

## Done when

The pose's pinched face triangulates (or the op refuses it with its reason, and
the row asks that), and the pin comes off.
