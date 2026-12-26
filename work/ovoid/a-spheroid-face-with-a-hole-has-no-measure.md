---
id: a-spheroid-face-with-a-hole-has-no-measure
kind: issue
title: A spheroid face with a hole has no volume or area, so tier 3 refuses its body where the sphere's is sound
status: open
opened: 2026-12-26
priority: P1
cost: M
---


The measure reads a spheroid face that is an iso rectangle, and refuses
any other as unbuilt: `iso_or_unbuilt` and the two rim readings in
`crates/geom-brep/src/props/curved/spheroid.rs` (`PropsError::KindUnbuilt
{ Spheroid }`). So check 7 of tier 3 refuses the body as
`VolumeUncomputable`, whatever else is sound in it. A zone of a ball
with a notch cut in its wall passes; the same body on a spheroid is
refused, at equal radii too.

Every other reader at rest takes such a face, so this is what stands
between a cut spheroid and rest:
`a-plane-cuts-a-spheroid-by-pulling-the-plane-back-through-the-stretch`
needs it for any plane that leaves a hole or an edge aslant.

**Done when** a spheroid face with holes, or bounded by plane sections,
has its enclosed volume and area as a sphere's has, and a notched zone
on a spheroid is at rest at every lane scalar. Then also hold, at tier
3, that a hole whose edge stands 12ε to 3000ε past its face's rim is
found (`CycleOffFaceSide`) at ratios of ten and a hundred to one either
way: today the missing volume refuses that body first, and the door's
own row (`a_point_between_two_edges_is_refused_and_not_on_them` and the
one before it, `crates/topo/src/spheroid_region.rs`) holds the reading.
