---
id: a-profile-arc-is-read-from-its-far-centre-and-charges-the-rounding
kind: issue
title: A profile's arc is read from a centre that can stand far off, and six readings charge the rounding that this costs
status: dispatched
opened: 2026-12-27
priority: P1
cost: M
branch: oneround/profile-far-arcs
refs: [site-rounding-charges-owed-a-re-posing]
---

**The rule** is `crates/geom-core/README.md`: "Conics" (a conic is held about its centre, or about a point of the arc that it serves) and "No site holds a rounding bound".

**The finding.** A profile's arc (`profile::seg::ArcGeom`, over `geom`'s `Arc2`) is read through its centre and radius. A nearly straight arc has its centre far off: a 1 m chord with a bow of 1 µm has a radius of 125 km. A distance off its circle is then a small difference of two large numbers, and it loses what the radius rounds to. Six sites of `crates/profile/src/seg.rs` charge for that, each marked `far-centre`: `resolution_headroom`, the ellipse's checks beside `EllipseCheck`, the joint's reading, `arc_clear_of_carrier`, `span_excludes` and `end_clear_of_circle`. The last three are charged for arcs of 1e5 m and more, and their rows go red without it (PR 11024). This is U10 of the census on `site-rounding-charges-owed-a-re-posing`.

**What would close it.** The readings are posed so that they lose nothing at a large radius, and the charges go. A distance off a circle can be read from a point of the arc, the direction there and the curvature, with no centre in it. What a site then still needs, and why, is for the unit to find: `span_excludes` also has a full turn's own trouble, where the bow point is made over `cos(sweep/4)`, and that is a divisor that vanishes and not a far centre.
