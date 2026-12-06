---
id: sizes-are-read-back-out-of-extent-levers
kind: unit
title: Ten sites read a size back out of a lever and use it as geometry
status: closed
opened: 2026-11-20
priority: P1
cost: M
branch: oneround/sizes-from-geometry
pr: 7628
closed: 2026-12-01
---


`Lever::length` is "the exit, not an entrance" (`geom_core::Lever`'s doc): a lever read back as a length is a margin's business. Ten sites on main read one back and use it as geometry: a radius, a point, a direction's scale, a domain's size. It is the shape PR 7143's review refused in that PR's own records (a record holding a lever and reading its radius out of it), and these are older than that unit. Each was read in the tree at `df4f0fcb`.

- `geom_brep::implicit::min_radius_of_curvature_toward` — returns `curvature_lever_arm(s, p).length()` as a radius of curvature.
- `geom_brep::conic_bend::ConicDeparture::of` — `dir: tangent.normalize() * extent.length()`: a departure vector scaled by the edge's extent lever.
- `geom_brep::intersect::cone_cylinder_section` — `Margin::of(below.length() - station.abs())` (`coc_station_reach`): a lever's length compared with a station as a distance.
- `topo::bound_side::BoundSupport::point` — `base + dir.normalize() * self.lever().length()`: a point placed at a lever's length.
- `topo::star::walk::Bound::ray` — `self.dir * self.reach.lever().length()`: a ray scaled by a lever.
- `topo::solid_contain::face_holds` and `ray_crossings` — `Margin::of((q - apex).norm() - reach.length())` (`bool_cone_partial_reach`, twice): a face's reach lever read as a radius about the apex.
- `topo::boolean::vtxfac::held_reads` — an `ExtentBall::unsourced` about `p` whose radius is the shortest arm's length: a region built from a lever.
- `topo::link::Link::of` — `.fold(reach.length(), |r, l| r.min(l))`: the reach lever's length folded with segment lengths into the link's radius.
- `topo::offset_derive::plane_wall_section` — a sum ending `+ extent.length()` that sizes an `SsiDomain`.

**Wanted:** each reads its size from the geometry the lever was read from (the cover, the carrier, the stored points), and the lever is kept for the margin.

**Left by the converting unit (PR 7628), one line each:**

- `ConicDeparture::of`: `dir` is the unit tangent times the extent lever, a vector read both as a lever and as geometry, the records question: `sector-bounds-pack-a-direction-and-its-lever-into-one-vector`.
- `BoundSupport::point`: places a point at the bound's lever along its direction, the same packing: `sector-bounds-pack-a-direction-and-its-lever-into-one-vector`.
- `Bound::ray`: scales the bound's direction by its lever for readers of both, the same packing: `sector-bounds-pack-a-direction-and-its-lever-into-one-vector`.
- `cone_cylinder_section` (`coc_station_reach`): the honest read is the consumed region's window along the cone's axis, which needs the function to take a `&Reach`, on PR 7442's ground: `apex-reaches-read-a-lever-as-a-window-along-the-axis` (sect).
- `vtxfac::held_reads`: `PlannedRun.order` holds a lever and no region, the records question again: `sector-bounds-pack-a-direction-and-its-lever-into-one-vector`, and `pierce-and-rim-balls-are-built-from-an-arm` (heldrecords).

**Corrections to this row, checked against `9863cf938` by the converting unit (PR 7628):**

- The ten sites stand as listed. The unit converted five of them (`solid_contain`'s two among them) and left five.
- `BoundSupport::point` is not an independent site: `star::walk::departure` hands it `ConicDeparture.dir`, the scaled vector, whose scale it normalizes away and re-applies from the lever.
- `cone_cylinder_section` takes `impl Into<LeverBounds>`, and its station check reads `below`.
- `vtxfac::held_reads` labels itself "Unsourced lever".
- Siblings the row did not name, which the unit converted: `FaceGeo::PartialWall`, `offset_derive::pair_section`'s slab, `session_box::box_decided`, the plane mate's reach (`editor-core` `mate/value.rs`), `solid_contain`'s trimmable cone arm (`RuledFaceRegion::scale` read as a radius), and the face's far side read back out of a lever by `link`'s cleared fan and `census`'s edge fan.

## Closed (2026-12-01, PR 7628)

The sites that read a size back out of a lever and used it as geometry read the geometry instead: a ball's range along a ray, a wall's reach from a point as its control net's hull, a ruled face's reach as one field (a wall's radius or a cone's ball about its apex), the curvature radii in one home, the session box's reach from a point (rounded outward), and the trimmable cone's ball about its apex. A wall net with a point that is not finite refuses by that point, as the SSI door refuses its operand.

What is left, each on its own row or listed in the sections above:

- the sites named and not converted, one line each above, with the rows they were filed on;
- `Lever::session_box()` is the box's half-side where its far corner stands √3 times that from the centre: `the-session-box-lever-is-the-boxs-half-side-where-its-far-corner-stands-root-three-times-that`;
- the gesture read-back's lever (ONEHOME's row).
