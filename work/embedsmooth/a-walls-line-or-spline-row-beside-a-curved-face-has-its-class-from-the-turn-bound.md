---
id: a-walls-line-or-spline-row-beside-a-curved-face-has-its-class-from-the-turn-bound
kind: issue
title: A wall's line or spline row beside a sphere, a cylinder, a cone or a torus has its class from the stations and the turn bound alone
status: open
opened: 2026-12-25
priority: P2
cost: M
---


`curved_cover` (`crates/geom-brep/src/contact.rs`) reads how a spline wall
meets a curved analytic face along an arc rim of the wall, over the whole
edge. It takes no other row. So these go unread there:

- a wall's straight side along a cylinder's or a cone's ruling;
- a wall's row on a spline carrier that a cylinder, a cone, a sphere or a
  torus holds;
- any row beside a spindle, an arc rim among them, whose normal field is
  chosen by the carrier (`Field`).

A crease there is still carried by the turn bound. A smooth join is unread,
and a crease that changes sign between the stations is not found.

**What is in the way.** The sine is the same polynomial on a line or a
spline. A cone's arm closes at its apex, so along a ruling its margin needs
the arm as a factor (`Ruling`), which this cover does not carry. And an arc
rim that this reader leaves undecided falls back to the turn bound
(`contact_over`), where a line or a spline row's undecided reading is the
answer, so widening it can refuse a body that builds today.

Found while building the arc rim's reading for
`work/lathe/a-lofts-refined-arc-sub-walls-crease-between-their-sections.md`.
