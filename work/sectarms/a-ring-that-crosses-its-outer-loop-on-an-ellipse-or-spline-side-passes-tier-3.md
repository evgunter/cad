---
id: a-ring-that-crosses-its-outer-loop-on-an-ellipse-or-spline-side-passes-tier-3
kind: issue
title: "`ring_side` reads a ring's nesting at its vertices, and the crossing check skips ellipse, spiric and spline sides, so a ring that crosses its outer loop on one passes tier 3"
status: open
opened: 2026-12-23
priority: P0
cost: M
---

Found by the reviewer of PR 10130, 2026-12-23. Run on that PR's head,
which does not touch `crates/topo/src/validate.rs`.

`ring_side` places a ring in its outer loop by the ring's vertices. The
contact arms that would find the two loops crossing skip every edge on an
ellipse, a spiric or a spline ("the recorded residue: Ellipse, Spiric and
Nurbs carriers"). So nothing tells a ring that crosses from one that is
nested.

**The pose**, on a hand-built lamina, at ε 1e-6, 1e-9 and 1e-12: the
plane z = 0.4·x and the unit cylinder about z. The outer loop is the
triangle with corners at radius 1.2, at 0°, 120° and 240°. The ring is
three arcs of the plane's ellipse on the cylinder, between the points at
radius 1 on the same angles. Every vertex of the ring is inside the
triangle, and each arc bows out through one of its sides.
`tier3_local_checks` returns the same twelve words as for an outer loop
at radius 3, which is right.

## A closed solid finishes with it (2026-12-23), so this is a P0

`topo::finish` returns `Ok`, with no finding, at ε 1e-6, 1e-9 and 1e-12,
on a solid whose hole runs out through its side. Public doors only:

1. Extrude the plate x ∈ [−5, 5], y ∈ [−5, 0.6], z ∈ [−3, 3] with a
   D-shaped hole: (−1, 0) → (1, 0) straight, and back by an arc of bulge
   0.3, whose top is at y = 0.3.
2. `topo::split` it by the planes of normal (−0.4, 0, 1) through z = ±0.5
   and keep the middle. It is valid (volume 55.592890), and its caps are
   tilted, so the hole's rim arcs are ellipses.
3. One `Construct::set_face_surfaces_describing`: the hole's curved wall
   goes onto the unit cylinder about z (`Rechart::new`), its two rim arcs
   become that cylinder's ellipses, and its lines are carried
   (`carried_redescriptions`). The rim now reaches y = 1, which is 0.4
   past the plate's side, and its four vertices stay at (±1, 0).

The volume is 54.429204, the plate less π/2, so it counts the part of the
hole that is outside the plate. The contact census does not name the
hole's wall crossing the side either. A crossing of 0.001 passes too (the
plate x ∈ [−1.5, 1.5], y ∈ [−0.5, 0.999], volume 2.926204).

`validate_geometric` on the body as it was re-described gives one
finding, `Pcurve { Unminted }` on the re-charted wall, which the honest
controls give too. Some plates refuse `NegativeVolume` instead, by their
size and not by the crossing's depth; not traced.

**Not checked:** a spline side on a flat cap, a STEP file as the door,
and whether a verb alone can make such a body.

`an_ellipse_bearing_outer_loop_is_decided_both_ways` says that no
crossing is assumed on such a loop. The closed item
`work/topo/tier3-accepts-a-ring-outside-its-outer-loop.md` covers nesting
and not this.

## Who has which half

The face's half was known: RESTFRONT's
`check-9-meeting-arms-silent-off-a-plane-and-on-ellipse-spiric-nurbs-edges`
(P3, as no closed solid was known to pass) and PLANAR's
`check-9-reads-ring-against-outer-through-the-plane-instance` (the
ellipse on a plane face, parked). PR 9830 reads a planar face's loop
against itself, and a ring against its outer loop is the next pair for
the same arm. The census's silence between the two walls has no row but
this one.

## Done when

A ring's crossing with its outer loop is decided on every carrier, or the
face refuses, typed, where it can't be. The census names the walls'
crossing, or the item says why it need not. The solid above is a row.
