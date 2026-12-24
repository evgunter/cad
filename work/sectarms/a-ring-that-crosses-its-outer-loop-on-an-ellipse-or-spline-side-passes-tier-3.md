---
id: a-ring-that-crosses-its-outer-loop-on-an-ellipse-or-spline-side-passes-tier-3
kind: issue
title: "`ring_side` reads a ring's nesting at its vertices, and the crossing check skips ellipse, spiric and spline sides, so a ring that crosses its outer loop on one passes tier 3"
<<<<<<< HEAD
status: open
opened: 2026-12-23
priority: P0
cost: M
=======
status: closed
opened: 2026-12-23
closed: 2026-12-23
priority: P0
cost: M
refs: [a-ring-that-crosses-its-outer-loop-on-a-spline-side-passes-tier-3, the-at-rest-gate-certifies-embedding]
pr: 10215
>>>>>>> origin/main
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
<<<<<<< HEAD
hole that is outside the plate. The contact census does not name the
hole's wall crossing the side either. A crossing of 0.001 passes too (the
=======
hole that is outside the plate. A crossing of 0.001 passes too (the
>>>>>>> origin/main
plate x ∈ [−1.5, 1.5], y ∈ [−0.5, 0.999], volume 2.926204).

`validate_geometric` on the body as it was re-described gives one
finding, `Pcurve { Unminted }` on the re-charted wall, which the honest
controls give too. Some plates refuse `NegativeVolume` instead, by their
<<<<<<< HEAD
size and not by the crossing's depth; not traced.
=======
size and not by the crossing's depth (traced below).
>>>>>>> origin/main

**Not checked:** a spline side on a flat cap, a STEP file as the door,
and whether a verb alone can make such a body.

`an_ellipse_bearing_outer_loop_is_decided_both_ways` says that no
crossing is assumed on such a loop. The closed item
`work/topo/tier3-accepts-a-ring-outside-its-outer-loop.md` covers nesting
and not this.

<<<<<<< HEAD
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
=======
## Traced (2026-12-23), main at `f173a0cc21`, ε 1e-6, 1e-9 and 1e-12

`crates/sweep/tests/walls_of_one_solid_that_cross.rs` holds the bodies.
The crossing passes for two reasons, and each has its own owner.

**The face's half, on ellipses: closed here.** Check 9's contact arms
skipped every pair of edges with an ellipse, spiric or spline in it, so a
ring whose vertices all stand inside its outer loop was called nested. A
sixth arm (`validate::spans_meet`) reads the pairs with an ellipse through
`geom_brep::curve_pair::meet`, against the outer loop and against every
other ring of the face. Any meeting refuses, a touch as well as a crossing
(`RingMeetsOuter`, `RingMeetsRing`), because a face's cycles do not meet
(DESIGN `[topology.tiers]`), and circles already answered so. A pair in
band refuses `RingContactEscalated` or `RingPairContactEscalated`, and a
reading that does not finish refuses `RingContactUnread` or
`RingPairContactUnread`. The solid above refuses at its finish, on both
caps, at every ε.

**The face's half, on splines, spirics and periodic edges: RESTFRONT's**
(`work/restfront/a-ring-that-crosses-its-outer-loop-on-a-spline-side-passes-tier-3.md`,
P0). The same crossing with a spline rim on a flat cap still finishes, as
does one spline ring through another. Reading splines as the reader stands
would refuse honest thin skins, which that row measures.

**The walls' half: EMBEDGATE's**
(`work/embedgate/the-at-rest-gate-certifies-embedding.md`). The finish
searches for no meeting: `AtRestBody::validate` runs
`census::confirm_only` over the records it is handed. That is DESIGN
`[topology.tiers]`'s *Not yet*, and Ev's PR 9621 rules that inside one
solid the embedding question is the one search for an unstated meeting.
So walls that cross away from every planar cap still finish. A verb alone
makes such a body: a two-section loft whose two holes change sides. Its
rings are nested on both caps, and tier 3′ passes it too, since the census
reads no crossing of two spline walls inside one solid.
`clearance::embedded` names it.

**What stays outside both:**

- An outline that crosses itself is one loop against itself, RESTFRONT's
  `tier3-never-checks-a-planar-loop-is-simple`.
- Two loops of a face on a curved surface, RESTFRONT's
  `check-9-meeting-arms-silent-off-a-plane-and-on-ellipse-spiric-nurbs-edges`.

**A STEP file** is read by tier 3′ on import, which refused this solid and
every crossed body but a loft whose walls are twisted: that one imports
as a finished solid. Run by hand, with no row.

## `NegativeVolume` on some plates

It is raised by two readings, and both are of the crossing.

- **The volume**: it takes the whole hole away, the part outside the plate
  too, so a plate whose cross-section is under the hole's `π/2` reads
  negative (x ±1.2, y in [−0.05, 0.6], area 1.56).
- **The side at infinity** (`side_reader::side_at_infinity`): a ray aimed
  at one face from beyond it. On the plate x ±1.5, y in [−0.5, 0.6], whose
  volume reads positive, the first face aimed at is the plate's side, at
  x = 0.18. The ray meets the hole's wall, which stands out at y = 0.98,
  before it meets the side, and that wall faces the other way, so the
  solid reads inside out. Which face comes first, and where on it the ray
  is aimed, follow from the order of the two cuts and the plate's size,
  and that is why the refusal went by size. Cut the other way round, the
  same plate finished.

A solid whose walls cross has no one side at infinity, so neither reading
is wrong by itself. Check 9 refuses all of these first now.
>>>>>>> origin/main
