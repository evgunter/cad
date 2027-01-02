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

## 2026-12-23: the line half is built; the curved edge's confirm and search are owed here (REACHHOLD)

`reachhold/line-in-a-curved-wall` records and confirms a line edge lying
in a face, planar or curved, and closed the row that carried the confirm
(`an-edge-face-record-off-a-line-and-a-plane-has-no-curve-touch-lane`). A
curved edge is not read by the same code: it needs its span split into the
runs a face holds along a conic, and the edge's walls read beside a curve
that bends in the face, where a line's stand still along it. So this row
also owes:

- **The confirm.** `census::confirm_edge_face` reads a curved edge lying
  on the face's carrier through `census::point::lies_in_face`: stale where
  it lies outside the face, else `ContactReach::NoLane`, held on its
  citation. A producer that mints the row before the confirm has a lane
  lands a record held unread.
- **The search.** The census finds a line edge in a face only
  (`sweep_edge_face`, `sweep_edge_in_curved_face`), so a closed circle
  lying in a plane face it does not bound, both walls going into the face's
  material, passes unread (the slab `brick((-3,3),(-1,0),(-3,3))` less the
  full revolve about y of the triangle `(1,0),(0.5,-0.5),(1.5,-0.5)`,
  merged coplanar).

## 2026-12-25: a ring on its lowest circle has no record to hold (PR 11219)

A ring standing on a plate on its lowest circle, where that circle is an edge
between two of its walls, is a sound body. The census used to clear it with the
circle's corner on record, since one corner cleared a whole wall. It reads each
wall's touch now, so the touch along the circle has to be on record, and
nothing can be recorded for it: with the corner on record 3 findings are left
and the census names no more to record, and a record of the circle and the
plate's top is refused (`ContactLane(NotCertifiable)`, "the census builds no
curve-touch lane"). The refusal is loud, and the body has no way through until
the confirm above is built. Measured by that PR's review.

## 2026-12-26: a circle that touches a plane face is recorded and confirmed (TANG)

A whole circle in a plane face is read at once (`census::point::lies_in_face`): it meets no edge of the face's boundary, its vertex is inside the face, and neither of its own two faces goes into the face's material. A face tangent to the plane along the circle is read by the `Tangent` table, material sides included. A plane, a cylinder, a cone or a sphere that leaves at an angle is read at one point, since it is turned about the circle's axis.

The Boolean records such a circle where it glued one of the edge's own faces `Tangent` to the plane (`reduce::settle_in_face`). So a ring standing on its lowest circle passes tier 3 prime with the circle on record, and so does part of a ring that a cylinder or a cone cuts off there.

**Still owed:**

- an arc, which needs its span split into the runs the face holds, with each end backed;
- an ellipse, and a circle on a torus or a spline that leaves the plane at an angle;
- a circle neither of whose faces is glued to the plane, which the confirm reads and no Boolean records;
- a closed edge in a curved face. Until it is recorded, the glue door leaves a touching circle unglued where a seam of one face rides it and the other face is curved (`glue::decided_glue`), so a ball in the hole of a ring whose parallel is on the circle refuses. Glued, its union builds at the right volume, with one vertex on record and tier 3 prime undecided;
- the search, which finds no curved edge in a face.
