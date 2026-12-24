---
id: step-imports-round-one-record-join-reads-axes-not-cells
kind: issue
title: STEP import's one-record join of two round records reads the axes' gap levered at the faces' reach, not the faces' cells against the kept record
status: open
opened: 2026-12-06
priority: P3
cost: M
---

Found by the TOPO class-read lane's minter sweep (branch `topo/glued-class-read`, 2026-12-06), which routes every act that leaves several faces on one record through one class reading of the cells it moves (DESIGN `[verdicts.closeness]` and `[coincidence.door]` as revised by `[ev]` PR 8544).

STEP import's own act (`crates/step-import/src/one_record.rs`, module docs and `round_gap`) reads two **plane** records at the faces: the farthest boundary carrier of one group from the other group's plane. That agrees with the class rule. A **round** pair (cylinder, cone, sphere, torus) is read instead as how far apart the two axes stand at the ends of the faces' extent, with centre or apex offsets, a tilt levered at the faces' reach, and the difference of the radii. That is one carrier levered against another, which PR 8544 rules out as the license. It is not each moved face's cells read against the record they land on.

The planar case's argument (distance from a plane is affine on a face's convex region) has no counterpart for a round surface, so it is not clear whether this lever over-reads or under-reads the cells. The point-to-surface residual (`geom_brep::implicit_residual`) reads every analytic kind. `topo`'s mint (`one_record::mint`) uses it at the vertices and the edges' certification samples.

**Read again, 2026-12-23** (branch `importgate/one-record-sets`): the lever is
the same, taken now over each face that would move and not over both groups'
faces together. Planes read the face's boundary and its own plane against the
other record; a round face is still read by its record alone, never by its
boundary's cells.
