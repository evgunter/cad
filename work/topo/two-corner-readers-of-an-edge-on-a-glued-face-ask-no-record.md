---
id: two-corner-readers-of-an-edge-on-a-glued-face-ask-no-record
kind: issue
title: A pierced face and a vertex on a plane read an edge glued to the face by measurement, not from the glue's record
status: closed
opened: 2026-12-24
priority: P1
cost: M
branch: sectarms/a-fitted-edge-lies-on-its-glued-face
pr: 10706
closed: 2026-12-24
---

Found by the review of PR 10351.

## What

An edge that bounds a face glued one carrier with another solid's face is
on that face's surface, by the glue's decision
(`crates/topo/README.md`, "An edge that lies in the surface is on it").
Where a vertex of each solid meets, `boolean::sectors::side_read` reads it
so from the record (`BoundCurve::recorded` in `bound_side.rs`). Two other readers of a corner
against a face measure the edge again:

- the vertex-on-face pass, whose star is built against no partner vertex
  (`crates/topo/src/boolean/vtxfac.rs`, its `build_sectors` call), so its
  bounds hold no record;
- the reduction's section at a vertex on a plane
  (`crates/topo/src/boolean/reduce.rs`, `decide_vertex_on_plane`'s
  caller).

A fitted edge can leave a face it is glued on by an angle its reach
carries past the band, so both can refuse, or read a side, where the
record says `On`. The review saw a torus cut by the plane `x = 1.5`
refuse the union of its halves on one of them.

## Done when

Both readers take `On` from the record as the vertex pair does, with a
row each that is red without it, and the torus's halves unite or refuse at
another reading.

## Closed (SECTARMS, 2026-12-24)

Both ask the record first. The vertex-on-face pass builds its star with the
pierced face as the partner of each face glued one carrier with it, so an
edge's bound reads `On` from `Rides`, and a divider of a glued sector reads
`On` with it (`vtxfac.rs` `read_vertex_on_face`). A vertex of a glued face is
on the plane by `reduce.rs` `vertex_on_plane` with nothing measured. The rows
that are red without them: `a_cut_body_answers_its_own_tool_again` and
`a_glued_sectors_divider_in_band_at_its_arm_lies_in_the_partner`. The torus's
halves pass both and unite, but for a cut through its hole, which refuses at
another reading
(`work/sectarms/a-cut-torus-united-with-its-other-half-finds-no-ray-to-read-its-face.md`).
