---
id: two-arcs-of-one-circle-are-one-plane-only-as-one-value-and-not-to-the-band
kind: issue
title: Two shared arcs of one circle get one plane only where the circle is one value, so a rounded or an Interval body's pair is refused
status: closed
opened: 2026-12-24
priority: P2
closed: 2026-12-28
---

## Finding

`injective::planes_through` (`crates/topo/src/injective.rs`) offers a shared circle's plane for both of its arcs only where `on_one_plane` says the two circles are one: stored as one conic, or lifted to one value. Two valid bodies have neither, and a pair whose cell holds both arcs is refused `Departure`:
- **A body at `Interval`** stores no point circle (`Rim::stated` is `None`), and a turned circle's lift is a bracket.
- **Two arcs stored a rounding apart**, as two constructions of one circle can leave them. They are two circles to an exact comparison.

Two parallel lines already have an arm for this (`line_alike`, `banded_on`): the plane through the first lists it, and holds the second to the band.

## Fix

Do the same for the conics: each plane lists the arcs shown to lie on it, as now, and holds every other shared conic to the band (`banded_on`).

The reviewer of PR 10278 tried this. Arcs a rounding apart and `Interval` arcs then certified, and two faces one over the other, and two circles 100 ε apart, still refused.

It widens what certifies, so it is a unit of its own. Must refuse: two faces one over the other, and circles just under and just past ε apart **with the faces' own sides moved with them**. `two_faces_of_a_turned_sphere_are_parted_by_the_plane_of_their_two_arcs` moves the stored circle and leaves the sides, so with this fix its 100 ε case certifies, at every distance from 1e-3 ε up, and has to be rebuilt.

## Closed (2026-12-28): fixed

As the fix above says: each conic's plane lists the arcs shown to lie on it and
holds every other shared conic to the band (`planes_through`, `banded_on`).
`two_faces_of_a_turned_sphere_are_parted_by_the_plane_of_their_two_arcs` moves
the faces' sides with the arc, and
`an_arc_is_held_to_another_arcs_plane_by_its_sides_own_distance` is the row at
the reader.
