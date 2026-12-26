---
id: two-turns-the-same-way-along-one-loft-edge-tie-in-name
kind: issue
title: Two turns the same way along one edge of a loft tie in name, and so do the pieces beside them, on an ordinary vase
status: open
opened: 2026-12-25
priority: P2
cost: M
---

Found by a review of PR 10888.

**The input.** A 40 × 30 rectangle, a circle of four arcs and radius 8, and
a 30 × 40 rectangle, one above the other at even spacing, matched in order at
v-degree 2, with the circle started 20 degrees off the rectangles' corners.
The loft builds, and a seam turns four times.

**What happens.** A turn is named after its edge by the crease past it
(`Turn(Convex)`, `Turn(Concave)`), so the two turns of one seam that go the
same way have one name between them. They are entered as a tie, and a
reference to it is refused as one that names two things. A piece of an edge
is named by its two ends, so a piece between two tied vertices can tie as
well. Nothing is named wrongly.

**Why it is so.** The name says nothing of how many turns there are, so
that a turn slides along its edge, and another comes or goes elsewhere on
it, without a rename (`crates/editor-core/src/names/README.md`, "A loft's
edge that turns"). Two turns the same way have nothing but their order along
the edge between them, and an order is a count.

**Done when** the two are told apart by what the author drew, or the tie is
the ratified answer and its refusal says how to pick one of the two.
