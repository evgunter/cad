---
id: a-straight-visit-of-a-four-edge-vertex-is-two-pieces
kind: issue
title: A visit of a four-edge vertex whose two edges are one line is read as a corner's two pieces, so an unshared collinear edge's piece has no rate along it
status: open
opened: 2026-12-14
priority: P3
cost: M
---

## Finding

Found by the sweep of `embedchart/collinear-chain`.

- `present_plane` (`crates/topo/src/injective.rs`) reads a vertex the loop passes twice as its two visits' sectors (`Presentation::Sectors`), each visit through `pieces`.
- `embedchart/collinear-chain` reads a straight corner as one side only from the two-edge dispatch, so a visit whose two edges are one stored line is still a corner's two pieces.
- Where the pair shares one of that visit's edges, the piece across the other, collinear and unshared, has the vertex for its zero and no rate along its edge. That is the cause the straight corner fixes at a two-edge vertex, so such a pair splits to the floor and refuses.
- No witness reaches it.
- Fix when one appears: the straight reading per visit, argued against the Sectors arm's covering argument (each visit's sector held by its reading).


## 2026-12-15: PR 9408 may fix it, unmeasured

PR 9408's vertex rule (`parted_at_its_vertex`, from `first_order`) tags any piece whose zero is a shared vertex `V` alone, beside a shared edge, where `V` is decided on both faces' carriers. A Sectors visit's piece across an unshared collinear edge is such a piece, so a pair like this may now be parted at `V` rather than split. Where `V` lies a rounding off a carrier, the rule refuses. There is still no witness; measure one before closing this.
