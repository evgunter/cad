---
id: an-embedding-verdict-turns-on-the-order-of-a-faces-edges
kind: issue
title: An embedding verdict turns on the order of a face's edges
status: open
opened: 2026-12-29
priority: P1
---


## Finding

**One body, listed two ways, gets two answers.** A face lists its edges in the
order of their keys (`outlined` in `crates/topo/src/clearance.rs`, over a map
keyed by `EdgeKey`), and some reader of the pair takes an answer from that order.
So a change upstream that only renumbers a body's edges can move a verdict.

Measured 2026-12-29 on main `0c02a06d144`, `f64`, ε 1e-9: the two faces of the
ring in the "corner, 1 mm deep" union of `crates/sweep/tests/ellipse_torus.rs`,
asked alone with `clearance::embedded`, each face's edge list shuffled before it is
read and nothing else changed. Of the first 12 orders:

| orders | verdict | splits |
|---|---|---|
| 5, one of them the stored order reversed | `Embedded` | 2,357 |
| 7, the stored order among them | `Departure` at the vertex the faces share alone in the cell | 3,217 |

There is no third answer, so one choice between two edges is likely behind it.

PR 11156 moved this body's verdict that way: its merge `bd104e0bf97` and the main
before it, `0baf723a35c`, build the same body, with every vertex, surface and edge
carrier printed alike in full, and the pair goes from `Embedded` to refused.
The body's own row is
[a-drum-joined-with-a-ring-at-its-corner-lost-the-pair-that-shares-one-vertex-alone](a-drum-joined-with-a-ring-at-its-corner-lost-the-pair-that-shares-one-vertex-alone.md).

## Not known yet

- Which two edges, and which reader takes the first of them.
- Whether trying each in turn is enough, whether every candidate is as sound as
  the first, and what it costs in splits.
- How often a verdict moves with the order on other bodies.

**Closes when** no reader of the pair takes a verdict from the order, with a row
that asks this pair with its edges in more than one order.
