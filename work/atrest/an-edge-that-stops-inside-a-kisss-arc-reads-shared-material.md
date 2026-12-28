---
id: an-edge-that-stops-inside-a-kisss-arc-reads-shared-material
kind: issue
title: An edge that stops inside a kiss's arc reads as shared material, and the contact is dropped
status: closed
opened: 2026-12-24
closed: 2026-12-24
priority: P0
cost: H
branch: atrest/corner-in-a-touchs-arc
---

Asked by OVOID's orchestrator on `ovoid/meeting-kind`, and shown there by a
throwaway row (2026-12-24). Run on main too, at
`ad742c8cc` (that branch's merge base): the six poses give the answers below
there as well.

**The pose** (`census::arc_interiors`' frame and `add_piece`, default ε): the
upper half of the unit circle about `c` over its diameter, and an arc of the
circle of radius `r = 0.4` about `c + 1.4·v`, closed by its chord. The two
touch from outside at `c + v` and share no material. The second arc runs from
`π` and stops at `3π/2 + δ`, with `δ = √(2·0.9ε/(1/r + 1))/r`: just past the
touch, where the two circles stand `0.9ε` apart.

| The second arc | `face_interiors_meet` | `in_overlap_closure` at its end |
|---|---|---|
| does not stop there, `(π, 2π)` | `Ok(false)` | – |
| stops at the touch, `(π, 3π/2)` | `Ok(false)` | `Some(false)` |
| **stops past it, `(π, 3π/2 + δ)`** | **`Ok(true)`** | **`Some(true)`** |
| stops short of it, `(π, 3π/2 − δ)` | `Ok(false)` | `Some(false)` |
| **starts before it, `(3π/2 − δ, 2π)`** | **`Ok(true)`** | **`Some(true)`** |
| starts past it, `(3π/2 + δ, 2π)` | `Ok(false)` | `Some(false)` |

**Why.** `cones_meet` reads the vertex as a corner on the first arc. From
there the second arc runs back towards the touch, at the angle `√(2zκ)`
*into* the first face's side, because the gap that it has to close is not
read. So a wedge that is not there reads as shared.

**What a wrong answer does.** `Some(true)` says that the touch lies in the
overlap of a confirmed pair, so `Declared::confine` drops the
`UnrecordedContact`, and nothing is said. `Ok(true)` is a false witness of
shared interior. The same reading serves every vertex on a curved edge
(census passes 1 to 3, the `Corner` and `At` probes).

**It is not a reading at a meeting's point.** The vertex lanes place the
vertex on the edge and never call `curve_pair::meet`, so a kind on the
meeting does not reach them. `MeetingKind::AtEnd` says only that a span
stops there, and not whether the two are also tangent.

**A fix**, as that lane recommends it: `AtEnd` carries the touch's arc where
its end lies in one, and the corner reading asks `meet` about each edge of
the corner against the edge that the vertex is on. Where one has an arc, that
ray lies on the side of the other edge that the touch says (`Parting`), as
`touch_shares` reads a whole touch, and not where its tangent at the vertex
points. Whether profile validation needs
the same arc is not known; OVOID's
`the-seg-differential-agrees-with-the-plane-instance` will say.

**Done when** the table's six rows read `Ok(false)` and `Some(false)`, the
same six for one circle inside the other read shared, and neither moves with
`δ`.

**An edge's middle beside such an end reads the same way** (run on
`atrest/overlap-midpoint-in-an-arc`, 2026-12-24, default ε). The same two
circles, `r = 0.4`. The first arc is split `0.5` arcs past the touch, and the
second runs 1.2 radians either side of its middle, which stands `0.3` arcs
past the touch on the same side (an arc is the reach `√(2·0.9ε/(1/r + 1))`).
`census::meets_at`, asked at that middle, says `Ok(true)`, where with no split
it says `Ok(false)`. So it does with the split at `0.9`, `−0.2` or `−0.9` arcs
and the middle at `0.3`, `0.6` or `−0.4`; with the middle at the touch itself
it says `Ok(false)`. `curved::interior_meetings` drops a meeting at an end, so
`touch_answers` finds no touch, and `cones_meet` reads the tangents. It is a
probe of `shared_interior_witness`; `arc_interiors_meet` said `Ok(false)` in
all of these, since none of its pieces has its middle there. The overlap door
refuses beside such an end (`touch_arc::reads`), and the census can ask that
in place of `touch_arc::says` once its list keeps those meetings.

**Done when**, too, `meets_at` at that middle does not read shared.

## Closed

Two corners that the census reads share material where the order of their four
edges round the point has a gap that both cover (`topo::ray_order`). Each two
edges that leave nearly one way are ordered by what they do as they run
(`census::Leaving::of`): the touch whose arc holds the point says the side
(`touch_arc::about`), and two of which one ends before they are a band apart
run together (`touch_arc::beside`). `AtEnd` does not carry the arc: a touch
past an edge's end is no meeting of the spans at all, so the two carriers are
met about the point (`curve_pair::carriers_meet`).

The six poses, the same six for one circle inside the other, and both with
each edge cut there, are
`an_edge_that_stops_in_a_touchs_arc_answers_as_the_touch`. Lines and ellipses
are `an_end_in_an_arc_answers_as_the_touch_on_every_closed_kind`. The same
defect was in the reading of a line contact, and is mended with it.
The middle beside a split is
`a_middle_beside_a_split_in_the_arc_answers_as_the_touch`, and the overlap
door answers there too.

Left:

- `work/cpair/an-ellipse-that-stops-in-a-kisss-arc-refuses-on-its-stretch.md`
- `work/lever/a-corner-in-a-touchs-arc-is-read-by-tangents-outside-the-census.md`
