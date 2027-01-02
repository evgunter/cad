---
id: a-profile-arc-is-read-from-its-far-centre-and-charges-the-rounding
kind: issue
title: A profile's arc is read from a centre that can stand far off, and six readings charge the rounding that this costs
status: closed
opened: 2026-12-27
closed: 2026-12-27
priority: P1
cost: M
branch: oneround/profile-far-arcs
refs: [site-rounding-charges-owed-a-re-posing]
---

**The rule** is `crates/geom-core/README.md`: "Conics" (a conic is held about its centre, or about a point of the arc that it serves) and "No site holds a rounding bound".

**The finding.** A profile's arc (`profile::seg::ArcGeom`, over `geom`'s `Arc2`) is read through its centre and radius. A nearly straight arc has its centre far off: a 1 m chord with a bow of 1 µm has a radius of 125 km. A distance off its circle is then a small difference of two large numbers, and it loses what the radius rounds to. Six sites of `crates/profile/src/seg.rs` charge for that, each marked `far-centre`: `resolution_headroom`, the ellipse's checks beside `EllipseCheck`, the joint's reading, `arc_clear_of_carrier`, `span_excludes` and `end_clear_of_circle`. The last three are charged for arcs of 1e5 m and more, and their rows go red without it (PR 11024). This is U10 of the census on `site-rounding-charges-owed-a-re-posing`.

**What would close it.** The readings are posed so that they lose nothing at a large radius, and the charges go. A distance off a circle can be read from a point of the arc, the direction there and the curvature, with no centre in it. What a site then still needs, and why, is for the unit to find: `span_excludes` also has a full turn's own trouble, where the bow point is made over `cos(sweep/4)`, and that is a divisor that vanishes and not a far centre.

## Closed 2026-12-27

An arc's radius is asked against the half-extent that a body's carriers are
held to (`Band::stored_extent_width`, by `geom_brep`'s `stored_past_reach`)
before anything reads its circle, and past it the arc is refused by name.
Nothing builds from an arc past it: extruded, lofted, revolved and swept, at
half the bound to 1,000 times it, at three ε, every body from the bound up was
refused for its stored lengths. Within it a circle read from its centre rounds
inside the headroom, so the charges went, and no vertex form was needed. How
far an arc's end stands past its circle's nearest point is read from the
heading there, as a length along the arc. The rows named above went red
without the charge, though not each of them by a wrong answer: another reading
may still refuse the pair.

The sixth site, the ellipse's, has the same bound in its charge's place, asked
of the longer semi-axis. Nothing on main builds from an ellipse arc past it:
extruded, revolved, lofted and swept, at half the bound to 10 times it and
three ε, all were refused: a long one because the kernel builds no wall from
an ellipse arc of that kind yet, and a nearly round one, which is stored as a
circle's arc and does build below the bound, for its stored lengths.
