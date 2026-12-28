---
id: a-shared-edge-that-runs-down-two-near-legs-is-searched-as-one-piece-over-both
kind: issue
title: A shared edge that runs down both legs of a bend is searched as one piece over both where the legs stand close, so a valid bar spends the pair budget
status: closed
opened: 2026-12-28
closed: 2026-12-28
priority: P1
cost: E
refs: [the-at-rest-gate-certifies-embedding]
---

## Finding

A valid body that the gate would refuse, and that main's `clearance::embedded`
refuses today: SECTARMS's bar, a square bar lofted up one leg, over the top and
down the other, whose legs come close at a waist
(`the-at-rest-gate-certifies-embedding`, "one smooth wall that comes back on
itself"). Measured on main `4cd384029a8`, `f64`, debug build:

| gap | ε | main | with the search's hits asked again, below |
|---|---|---|---|
| 1e-3 m | 1e-9 | `Budget`, 5v1/6v1, 65,517 splits, 125 s | `Embedded`, 993 splits, 3.3 s |
| 1e-3 m | 1e-6 | refused on the gate: `Budget`, 145 s | `Embedded`, 993 splits, 3.1 s |
| 1e-3 m | 1.37e-12 | refused on the gate, at 1e-12: `Budget`, 147 s | `Embedded`, 993 splits, 3.6 s |
| 100 ε | 1e-6 | refused on the gate: `Budget`, 3v1/6v1, 111 s | `Embedded`, 1,373 splits, 3.3 s |

**The pair that spends the budget is not leg against leg.** It is two walls of
one leg, `5v1` and `6v1`, beside the square edge that they share. All but a few
hundred of the 65,533 splits are there, on the stretch of the waist where the
legs are closest, and they go on at every size of cell.

## Cause

`edge_piece` (`crates/topo/src/injective.rs`) finds the piece of the shared edge
that two cells can reach, for the graph that parts them (`graph_pieces`).

- It cuts the edge into 64 pieces of fixed length and keeps those whose boxes
  meet either cell's box.
- It answers the span from the first kept piece to the last. Only the two ends
  are then narrowed.
- The bar's edge runs down both legs. A piece of the other leg has a box as
  wide as its bend over a sixty-fourth of the edge, about 1e-3 m here, so where
  the gap is about that it meets the cell too. In 5,329 of about 6,000 searches
  the kept pieces were numbers 8 and 55, one on each leg.
- The span is then the whole bend. The edge turns right round over it, so no
  graph is built, and nothing else parts two curved walls across a curved edge.

The pieces do not shrink with the cells, so no smaller cell helps.

## What a fix needs

Ask a kept piece again in halves, and drop it where no half meets either cell.
That is what the last column did, to 2, 4, 8 and 12 halvings alike. The bar
turned off the axes needs more than 2.

- **It is local**, and sound by the function's own argument: a piece is dropped
  only once every part of it is shown to meet neither box, so the span still
  holds every parameter it must. No reading, tolerance or refusal changes.
- **The cost is boxes of the edge.** The body's whole ask is 3 s with it.
- **Must refuse still**: the bar at gap 0 and 0.5 ε answers `Crosses` with it,
  as before.

Whether the shared-edge change that the cost lane has in hand already does this
is to be read before anything is built.

## What it does not cure

- `a-spline-walls-two-legs-near-the-least-eps-apart-spend-the-pairs-on-square-cells`: the same bar at gaps under about 1e-8 m.
- A slot cut through the bar: refused at the slot's corners
  (`work/embedsmooth/a-reflex-corner-of-a-face-with-no-implicit-carrier-has-no-reading.md`).

## Closed (2026-12-28)

`edge_piece` asks each piece in halves until it is no longer than the cell's own
box, and keeps it only where a half still meets that box (`reaches_box`,
`crates/topo/src/injective.rs`). Where none does, no point of the edge is in
either cell, and there is no graph.

- The bar at 1e-3 m, as built and turned off the axes, is `Embedded` at ε 1e-9, 1e-6 and 1.37e-12. At 0 and half an ε
  its wall still meets itself, and at 5 ε, inside the band, it is still refused:
  `a_lofts_wall_that_comes_back_on_itself::a_bar_is_embedded_once_its_legs_stand_clear`.
- What makes dropping a piece sound is a row of its own, over drawn edges and
  boxes: `injective::edge_piece_rows`.
- The cost lane's change is in `graph_read`, another reading that cuts an edge into
  sixty-four. Neither does the other's work.
