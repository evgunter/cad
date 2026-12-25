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
`work/splice/a-loft-cut-in-two-does-not-unite-again.md`.

## What

A spline edge fitted within ε of its two faces can leave its vertex at a
slope of about ε over one span of the fit. A corner reads the edge as its
end tangent carried over the edge's whole reach, which is many spans long.
On the notch cuts of a loft that stands up to 29 ε off a face that the edge
is certified within ε of.

Where the glue's record puts the edge on a face of the corner, the line
cone knows that error. It charges it to every reading of the edge
(`link::Cone::recorded_off`), and lays the edge in its own face's plane
where it bounds that face (`sectors::line_fans`). Nothing else does:

- the line cone, where no face of the other solid is recorded with the edge;
- the sector pairs of a corner, which read a recorded edge `On` its own
  face (`boolean::sectors::side_read`), but order it against the other faces
  by its bare tangent (`sectors::within_signs`, `sectors::bound_read`);
- the cone of a vertex (`sectors::fans`, read in `boolean::vtxfac`), whose
  corners hold each edge's bare tangent as a bound. The line cone's did so
  too, and answered wrongly by it on hand-built wedges where another face
  stood about 12 ε off the recorded one and the tangents 29 ε off it.

So a face that leaves the edge at an angle below that error could be put on
the wrong side of it. Read off the code. No body is known that shows it: it
takes two faces that part by tens of ε over an edge's length.

## Done when

Either a fitted edge's direction carries the error that its fit allows, and
each corner reading is charged it, or a row shows why the order cannot turn
on it.
