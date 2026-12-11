---
id: a-curved-edge-lying-in-a-face-is-recorded-by-its-ends-alone
kind: issue
title: The Boolean records a curved edge lying in a face by its end vertices' rows alone, or not at all for a conic, so the arc's interior is unevidenced
status: open
opened: 2026-12-06
priority: P2
cost: M
refs: [two-coincident-curved-edges-touching-record-no-edge-edge-row]
---


Filed by HELDRECORDS' `stack-land` lane (PR 7481's merge of main, on the
orchestrator's ruling of the `Lies`-margin fork, 2026-12-06).

## What

Where the Boolean finds a conic edge lying in a planar face (the curve ×
face reading's `Pose::Lies`, `crates/topo/src/boolean/reduce.rs`, the
classification's "line lane's `(Zero, Zero)` posture"), it records the
edge's two end vertices on the face (`vertex_on_face`) and leaves the
interior "to the neighbour faces". No row decides the arc's interior on
the face. The pose's `Lies` now carries the within-band reader's margin
(`Pose::Lies(MarginDiag)`), so a row of the arc is citable, but the
Boolean's classification drops it. A conic whose ends are not on the face
records nothing at all.

The split (`SplitOn` of a curved edge, `edge_in_plane`) and the Boolean's
parting (`DecisionSite::ArcOnFace`, `boolean/slit.rs` `arc_on_face`) both
mint a row from that margin. The classification is the remaining door
that evidences an arc's interior by its ends alone.

## Relation

`two-coincident-curved-edges-touching-record-no-edge-edge-row` is about
the edge–edge row of two coincident curves. This row is about the
edge–face fact of one curve lying in a face. They are neighbours, not one
item.

## Owed

The classification mints an edge-on-face row of the arc from the pose's
margin, and its record cites that row.
