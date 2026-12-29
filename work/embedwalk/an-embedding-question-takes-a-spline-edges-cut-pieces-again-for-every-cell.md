---
id: an-embedding-question-takes-a-spline-edges-cut-pieces-again-for-every-cell
kind: issue
title: An embedding question restricts a spline edge's net again for every cell that cuts a piece, and that is most of a thin rod's time
status: closed
closed: 2026-12-29
pr: 12091
opened: 2026-12-28
priority: P1
cost: M
---

## Finding

From EMBEDGATE, 2026-12-28 (f64, ε 1e-9, opt-level 1).
`crates/geom-brep/src/pcurve_cache/held_row.rs` held a row's box and rate over
the 64 pieces of its span and read every other range afresh. Two readers ask
other ranges, the same ones for cell after cell:

- **`injective`'s pieces cut to a cell's columns** (`Pieces::cut_to`,
  PR 12036): cells side by side halve a piece at the same places.
- **An edge's image over its whole span**, read for every cell by the bow of
  one face off the other (`bowed_across`, on `embedgate/gate` only).

A range's box restricts the edge's net to it. PR 11224 made a fitted
section's spans quintic, and a restriction then costs about three times the
steps, so what was read again came to most of the question. The rod a
millionth short of a ball's pole, the same 6,418 splits before that merge and
after it, three runs each, alone on the box:

| | whole test | restricting spans |
|---|---|---|
| before PR 11224 | 64.1, 67.3, 67.9 s | 31 s |
| after it | 148.5, 155.0, 183.5 s | 126 s |

## What is needed

Keep every range a row reads, by its exact bits, for as long as the question
lives, with a bound on what is kept.

## Resolution (EMBEDGATE, 2026-12-29, PR 12091)

`geom_brep::HeldRow` keeps the box and the rate of every range read, by the
exact bits of its two ends, in two tables of 16,384 readings each; a full
table is cleared and filled again. The rod above takes 25.3 and 25.7 s, where
the same binary with only the 64 pieces kept takes 143.3 and 150.7 s.

Every cell's outcome is the same with either, on the rod, the donut turned a
quarter and the tube across a ball's wrap edge, at ε 1e-9, 1e-6 and 1.37e-12.
The table fills on the rod and the donut. One eight times as large never
does, and saves 4% and 8% of their time, so it is left.

**What is left.** With the ranges kept, about half of a question's time on a
ball outside a cylinder wall, a cone against a ball and a thin rod is still
restriction, in two other places: the shared edge's own curve
(`injective::edge_piece`, whose curve keeps its ranges already, so these are
first readings), and the distance from an edge's piece to a face
(`clearance::part_distance::distance_to_face`).
