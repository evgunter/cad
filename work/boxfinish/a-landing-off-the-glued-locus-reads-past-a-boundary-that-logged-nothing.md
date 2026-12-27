---
id: a-landing-off-the-glued-locus-reads-past-a-boundary-that-logged-nothing
kind: issue
title: A landing read off the glued locus goes on past a boundary reading that did not answer and logged nothing
status: closed
opened: 2026-12-26
priority: P0
cost: M
closed: 2026-12-27
branch: boxfinish/a-landing-asks-the-whole-stretch
pr: 11788
---


**The boolean could close a box on one place where an edge touches a face, though other members touch it
elsewhere, past the face's end too.** So a certificate could speak for members that it does not describe.
**Shown at the arm, and in no document**
("The box that closes wrongly", below). Cured; "What is left", at the end, is what stays open.

**How it was.** An edge whose parent face is glued `Tangent` to `face` meets it where it meets the glued curve,
and `first_landing` (`crates/topo/src/boolean/reduce.rs`) placed that one meeting in the face's trim.
Over a box the meeting is a place in a stretch (`Meeting::point`,
`crates/geom-brep/src/curve_pair.rs`), and a member's own can be past the face's boundary. What was
meant to hold the box was the arm's earlier reading of that boundary (`interior`): one left open leaves
its escalation on the log. But it hands on `Interior::Unseen` with nothing on the log

- where the edge is decided to meet the boundary at a vertex, or where not exactly one of its parents is
  covered: `sheets_part` answers `false`;
- where the reader of the two curves could not run (`MeetKind::Unread`): `boundary_refusal` answers `Ok`;
- where the pass finds a meeting that the placement puts on no boundary entity.

The first is driven below; the other two are read.

**Driven 2026-12-26**, by `curved_face_arm` and then `settled_on_locus`, at plain `Interval` and ε = 1e-9.
A unit wall with a steep rim, against a wall of radius 2 round it that ends at a height near where the rim
crosses the ruling the two are tangent along, with a vertex on its end's rim where the steep rim passes.
The box turns the ruling by ±1e-11 to ±3e-10, which slides the crossing by half an escalation to 30. In
the thirty closed boxes looked at one by one the vertex is within 7e-10 m of the steep rim, at the box's
middle and at two members.

- Of 90 boxes, 53 closed with nothing on the log: 24 landed in the face, 24 outside it, 5 on the vertex.
- One of those that landed in the face: ±1e-10, the crossing slid by ±3 escalations, the face's end 1.5
  escalations up. Its five members' own meetings, each read alone (`touch_on_glued_locus`), land in the
  face, in it, in it, on the vertex and outside it, with nothing open.
- All five members refuse in all 53, on the vertex against the edge (`geom::CarrierRead::Gap`, up to
  3.6e-8). That is rounding charged on the steep rim, an ellipse whose long half axis is 1,500 m here. It is
  the fixture's size and not the pose's, so it does not show that a member never builds.

Found by the review of PR 11671, which asked what holds the box.

## The box that closes wrongly

A slanted rim of 100 m a radian, the ruling turned by ±2.5e-10, so that the crossing slides by ±2.5e-8 m; the
outer wall ends 1.25e-8 m up, with a vertex where the rim passes. The box lands in the face with nothing open.
Its members at -1, -1/2, 0, 1/2 and 1 land in it, in it, in it, on the vertex and outside it, each with nothing
open. With the end 1.25e-8 m down the box answers "outside", and members land in the face.

Over 165 boxes at slopes 80 to 300, 8 closed though a member with nothing open landed otherwise.

**A document reaches the reading, and none is known to be certified wrongly by it.** A disc of radius 0.5 less
another that touches it along a ruling reads a landing so at every leaf
(`a_touch_beside_a_glued_ruling_certifies_interval`, `editor-core`), with the face's end far from it.

**The cure**: `first_landing` asks the face of the whole stretch
(`tangent_line::LocusPoints::asked`), as `census::point::edge_on_tangent_line` does. None of the 165 then
closes wrongly. A box with the face's end near is left open: between 4 and 8 slides of the crossing off, and
never nearer than the 10 ε that a member needs, it answers again.

**What is left** is boxes that stay open though every member agrees, and no box that closes wrongly:

- a steep edge over an end's rim with no vertex there, in another reading:
  `a-steep-edge-over-a-smooth-rim-leaves-its-pair-window-open-at-every-distance`;
- an arc that crosses a line in its plane, at sines of 1e-3 to 1: up to 8 to 10 slides off the end, on
  `ContainRead::Edge`;
- the same at sines of 1e-5 to 1e-2: none of 198 drawn boxes closes, all on `PolishRead::Placed`. Part of that
  range is a touch within ε, where no one place exists.

**Closes when** a box that lands off the glued locus holds no member that lands otherwise, whatever the
boundary's reading left.
