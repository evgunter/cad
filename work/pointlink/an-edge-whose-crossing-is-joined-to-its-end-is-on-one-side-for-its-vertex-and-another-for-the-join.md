---
id: an-edge-whose-crossing-is-joined-to-its-end-is-on-one-side-for-its-vertex-and-another-for-the-join
kind: issue
title: An edge that comes back to the split's plane within the band has its side read by its tangent at the vertex, and by the stretch past that meeting where its crossings are found
status: open
opened: 2026-12-28
priority: P1
cost: M
---


Found by the first review of PR 11970 and traced there (BOXFINISH, 2026-12-28). Main has it too. The
document is `a_flanged_cone_grazed_within_the_band_refuses_at_the_seams_foot` of
`crates/sweep/tests/a_plane_through_a_cones_apex.rs`: a cone of 30° or 45° on a flanged drum, split through its apex and
seam, a milliradian off tangency, at ε 1e-6. Without the flange the body is nowhere past the plane, and the split
answers it whole before it reads a vertex.

An edge leaves a vertex on the plane by a tangent that rises, and bends back to the plane within the band.
`splitting::classify::edge_roots` finds the second meeting and joins it to the start (`OnSpan::Joined`), so the edge has
no crossing there and goes on below. `plane_side::bound_side` reads the edge at the vertex by its tangent, and says that it
is above. The vertex then leaves a crossing of the face with nothing at its other end.
The split refuses that as `SliverSector` at the vertex, asked once the join has failed
(`classify::leaves_past_the_band`). It loses the answer, which is the flange's part past the plane and the rest.

## The cure to try

An edge with a crossing joined to its end is on the side that it keeps past that crossing. One reader for both, so
that the vertex and the crossings cannot disagree.

The Boolean asks the same of its own edges, at `boolean::reduce` (the `MeetingKind::Cross` arm with
`OnSpan::End | OnSpan::Joined`) and `boolean::face_reading`. **Not read** whether the two disagree there too.

## Done when

- Both flanged cones answer at ε 1e-6, by both normals, with volumes that sum, and at 1e-9 and 1.37e-12 as now.
- Slabs and cones are drawn about poses where an edge rises 0.3, 0.9 and 3 of the band's zeros before it bends back,
  against the main of that day by volume, and none is lost.
- Two of them over a box have their members' whole records.
- The Boolean's readers above are each named with whether they disagree.
