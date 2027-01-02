---
id: an-edge-on-the-closed-part-of-a-wall-that-parts-further-on-refuses
kind: issue
title: An edge on a spline wall's seam refuses where the wall's two ends part beyond the edge
status: open
opened: 2026-12-28
priority: P2
---

Found by the review of PR 11649. By reading, not run.

An edge on the seam of a closed spline wall lies inside the wall where each of the
chart's two ends holds it (`one_plane_across_seam`,
`crates/geom-brep/src/dihedral_side.rs`). Each end is asked by its image's
certificate (`PcurveCache::certify`), which compares the whole row of the net and
not the stretch that the edge runs along. So where the wall is closed along the
edge and its two ends part further on, the edge refuses, though the two faces are
one surface all along it.

It refuses and builds nothing wrong. No door was seen to build such a wall: a slit
that ends inside the seam would.

## Done when

The ends are compared over the edge's own stretch, with a row for a wall that parts
beyond it.
