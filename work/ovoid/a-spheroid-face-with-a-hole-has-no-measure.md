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

The door's rows hold it at ε = 1e-9, and not where the least radius of
curvature `m²/M` is near ε. At ε = 1e-6 and radii 1 by 0.01, where
`m²/M` is 100ε, a hole's edge 12ε to 300ε past the rim is found by no
reading: past about 22ε a point is too far off for `beside_an_edge`,
which wants the surface nearly flat out to it, and the image reader
answers from about `10ε·M/m`, 1000ε here. Between the two the point is
refused, and `crates/topo/src/one_region.rs` sets a refused vertex aside
once another of its cycle reads on the face's side. Only the missing
volume stops that body, so **whoever supplies the volume of such a face
closes this first**: the reading holds at ε = 1e-6 too, down to `m²/M` of
100ε, with a row, or the body is refused as undecided.
