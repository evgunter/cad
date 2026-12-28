---
id: the-booleans-readers-of-a-cones-apex-take-its-half-from-an-edges-slope
kind: issue
title: The boolean's readers of a cone's corner at its apex take the half from the way an edge leaves it, which a spline does not certify
status: open
opened: 2026-12-28
priority: P1
cost: M
refs: [a-cones-apex-is-read-on-the-half-its-seams-slope-points-at]
---

## Finding

By reading; no body was built. `ConeApex::nappe_axis` and
`ConeApex::onto_nappe_of` (`crates/topo/src/sector_face.rs`) turn the cone's axis,
or a ruling, toward a direction `like`, "a ruling the face leaves the apex along".
Their callers hand them a sector's `start`, which is the way an edge leaves the
apex. On a spline nothing certifies that, and it may point at the other half, as
[tier 3′'s own reader](a-cones-apex-is-read-on-the-half-its-seams-slope-points-at.md)
found. The callers:

- the boolean's fans (`boolean/fan.rs`: `nappe_offset`, the sector's sides, the
  one-cone ladder, a section's rulings);
- the splitter's ruling at an apex (`chord_join.rs`, `sector_shape.rs`);
- the star walk's divider (`star/walk.rs`), through `ConeApex::ruling_from` and
  its sweep's frame.

**What it would do.** The sector is then read on the half its face is not on. Not
known: whether a spline edge reaches these at an apex. A section through an apex is
a pair of rulings, so lines, and the import leaves no spline there, so it takes a
body made through the API's edge door. A wrong reading here ends in a body that
the result's own gate reads, tier 3′ with its reader mended.

**The cure** would be the same reading: the face's half from its corners
(`offset_nappe::face_nappe_reading`), handed to the sector with its cone.
