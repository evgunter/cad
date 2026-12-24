---
id: no-body-at-interval-holds-an-edge-along-a-face
kind: issue
title: No body at Interval holds an edge along a face inside its corner, so the finish of one is unproved there
status: open
opened: 2026-12-23
---

## Finding

Tier 3 keeps the side of an edge that leaves a vertex along a face (`Tier3Facts::edges_along`), and the embedding question is held to it (`injective::held_to_facts`). `the-question-does-not-read-the-side-tier-3-keeps-of-an-edge-along-a-face` asked for its bodies at `f64` and at `Interval`. They are at `f64` only: each is a hand-written STEP file, and import reads `f64`. No door that builds at `Interval` makes such an edge from a test's own sketch: a loft's segments are lines and arcs, and the bodies need an edge that bends off a face it does not bound.

What is read at `Interval` today: tier 3's own rows (`edge_in_corner::rows`), and the question's unit rows, whose geometry is enclosures on every body.

## What a row would add

That a finish at `Interval` keeps the side and passes it on. `a_difference_leaving_a_cusp_beside_a_tangent_box_builds` (`crates/sweep/tests/a_minted_vertex_on_a_curved_face.rs`) makes such an edge by a boolean at `f64`; the same body at `Interval` is the first to try.
