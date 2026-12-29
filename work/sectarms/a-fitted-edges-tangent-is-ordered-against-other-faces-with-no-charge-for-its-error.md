---
id: a-fitted-edges-tangent-is-ordered-against-other-faces-with-no-charge-for-its-error
kind: issue
title: A corner orders a fitted edge against other faces by its tangent, which is less accurate than the edge
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found while answering stop 14 of
`work/sectarms/a-loft-cut-in-two-does-not-unite-again.md`.

## What

A spline edge fitted within ε of its two faces can leave its vertex at a
slope of about ε over one span of the fit. A corner reads the edge as its
end tangent carried over the edge's whole reach, which is many spans long.
On the notch cuts of a loft that stands up to 29 ε off a face that the edge
is certified within ε of.

Where the glue's record puts the edge on a face of the other solid, the
reader of faces about a shared line reads the edge in its own face's plane
(`boolean::recl::laid_in_faces`). Nothing else does:

- the same reader, where the record puts the edge on no face;
- the sector pairs of a corner, which read a recorded edge `On` its own
  face (`boolean::sectors::side_read`), but order it against the other faces
  by its bare tangent (`sectors::within_signs`, `sectors::bound_read`);
- the cone of a vertex (`sectors::fans`, read in `vtxfac::cone_classes`),
  which asks no record: it measures a recorded edge off the wall that the
  edge lies on, and holds each edge's bare tangent as a bound of its
  corners. No result's shape turns on it, though it can refuse one
  (`VertexReadTwice`). Its classes are published
  (`BooleanNaming::edge_classes`), and `editor-core` names by them. The laying
  above does not carry over in a few lines: an edge there bounds two corners
  of the cone, so it would have to lie in both planes at once for the cone
  to close.

**What the cone of a vertex could answer wrongly.** An edge that lies on
the other solid's wall, `On` by the record, could be published `Out` or
`In`, where its tangent measures past the band off the wall. `editor-core`
would then say that the edge enters or leaves the other solid at that
vertex. None was found: two halves of a loft share no more than the cut, so
an edge is `On` where it runs along the cut and `Out` elsewhere, and every
class published for the unions of the cut loft's table (three lofts, three
cuts, both orders, and two cuts of a rod) is that one at ε = 1e-9, 1e-6
and 1.37e-12.

What was found is vertices with no class (`BooleanNaming::unread_partners`).
At 1e-9 the notch cuts, and the round loft cut in y, leave 4 to 16 rows
unread each, and the ones looked at all name an edge whose side of a face
the cone reads in band (`LinkRead::Plane`). A name that needs a class there
refuses, saying so.

So a face that leaves the edge at an angle below that error could be put on
the wrong side of it. The reader about a line did so on hand-built wedges
before it read the edge in its plane, with another face about 12 ε off the
wall and the tangents 29 ε off it.

## Done when

Either a fitted edge's direction carries the error that its fit allows, and
each corner reading is charged it, or a row shows why the order cannot turn
on it.
