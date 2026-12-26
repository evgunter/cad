---
id: a-bore-with-a-web-across-it-is-not-split-by-a-plane-that-leans
kind: issue
title: A bore with a web across it is not split by a plane that leans
status: closed
opened: 2026-12-26
priority: P1
cost: E
closed: 2026-12-26
---

## The shape

The brick `[-2,2]² × [0,2.5]` less a rod of radius 1 about `z`, united with the web
`[-0.1,0.1] × [-2,2] × [0,2.5]`. Split at `(0, 0, 1.25)`, it is cut by a level plane
and refused by one that leans: "two holes of one outline of the section cannot be shown
apart". A web 0.8 thick refuses too. Found by the review of #11313.

## Why

The section's two holes each have an arc of the one ellipse that the plane cuts the bore
in. `edges_clear` (`crates/topo/src/splitting/section_loops.rs`) took two arcs of one
curve for a contact, by `Meetings::shared`, which says that they are one curve and not
that they meet. It asks `Meetings::meets` now, and
is no longer asked of two ellipses, which check 9 had read before it, and rightly.

A level plane cuts circles, which another reader decides, and rightly.

The other readers of `shared`: only two conics are ever read as one curve while they
stand apart, so a reader of splines or lines is not concerned.
`census/curved.rs::meeting_at_an_end` named no end for two arcs of one circle that end
together, against its own contract, and is mended with a row. Nobody has a body on which
that shows.
