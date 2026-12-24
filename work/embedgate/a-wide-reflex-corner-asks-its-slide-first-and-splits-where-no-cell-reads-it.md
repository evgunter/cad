---
id: a-wide-reflex-corner-asks-its-slide-first-and-splits-where-no-cell-reads-it
kind: issue
title: A reflex corner of two very wide curves asks its slide first, so it splits where no cell reads it
status: open
opened: 2026-12-24
priority: P3
cost: E
---


## Finding

Measured on `embedgate/gate` at `be8ea023f5` with PR 10411 merged in, at ε = 1e-9, 1e-6 and 1e-12, on the body of `cut_corner_rows::a_corner_no_smaller_cell_cuts_is_refused_at_once`: two faces that share one vertex, each with a corner of two circles there, 270° wide.

From a radius of `5e14·ε` up, the pair is split and not refused at once. Main refuses it at once.

`present_curves_corner` (`crates/topo/src/injective.rs:19339`) asks `slides_within` of both edges' ends first, and answers `Local`, that a smaller cell may help. At that radius the rounding in the end's place is wider than ε, and no smaller cell changes that. The refusal of a corner past a straight angle, `Structural`, comes after it (line 19350). `slides_within` is `cea7c638af`'s, and main does not have it.

**What it costs.** Splits, up to the pair's budget. Nothing is certified by it. `5e14·ε` is 500 m at ε = 1e-12 and 500 km at 1e-9, past the session box.

## Next

Nothing now. If it is mended, the angle is to be asked before the slide, or the slide is to answer `Structural` where its own enclosure is wider than ε at the vertex's parameter, which no cell moves.
