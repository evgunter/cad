---
id: a-spheroid-face-with-a-hole-has-no-measure
kind: issue
title: A spheroid face with a hole has no volume or area, so tier 3 refuses its body where the sphere's is sound
status: closed
opened: 2026-12-26
priority: P1
cost: M
closed: 2026-12-27
pr: 11774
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

## Closed

PR 11774 measures a spheroid face of any loops: parallels and meridians by a
closed form, an edge aslant by a certified quadrature.

**The hole past the rim is refused**, at the small zone too. The point
readers still find nothing there at ε = 1e-6 on radii 1 by 0.01, as this row
says. The measure itself asks that no edge of the face meets another but at
a vertex (`EdgesApart`, `crates/geom-brep/src/props/curved/spheroid/apart.rs`),
and with it left out that body passes tier 3, from 12 ε to 90 ε past. A face
of one loop that crosses itself is found by that question alone a few ε past,
at every ε. Thousands past, or 90 on radii 1 by 0.1, tier 3 refuses it before
it asks for the measure, as a face with a pole that is no vertex
(`ChartSingularityNotAVertex`).
A hole past the rim whole crosses nothing, and the point readers find it.

What holds it at tier 3, at ten and a hundred to one either way, is
`crates/sweep/tests/a_spheroid_face_whose_hole_leaves_it_is_refused.rs`,
whose sound twins pass. They are at `f64`. At the other lane scalars the
measure's own rows hold such faces
(`crates/geom-brep/tests/a_spheroid_face_measures_its_closed_form.rs`), and no
row brings a notched zone to rest there.
