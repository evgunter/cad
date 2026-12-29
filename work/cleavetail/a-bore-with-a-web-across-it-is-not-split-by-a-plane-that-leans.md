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
in. The split asks check 9 of them, which read them apart, and then a reader of its own,
`edges_clear` (`crates/topo/src/splitting/section_loops.rs`). That took two arcs of one
curve for a contact, by `Meetings::shared`, which says that they are one curve and not
that they meet. It asks `Meetings::meets` now.

A level plane cuts circles, which another reader decides, and rightly.

The other readers of `shared`: two conics are read as one curve while they stand apart,
and two lines or two spans of one spline are not.
`census/curved.rs::meeting_at_an_end` named no end for two arcs of one circle, or two
straight edges, that end together on one line, against its own contract. It is mended with
a row. A union of blocks reaches it (the review of #11467), and no name or verdict of one
is known to change.
