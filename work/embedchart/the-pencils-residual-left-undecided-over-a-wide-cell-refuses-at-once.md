---
id: the-pencils-residual-left-undecided-over-a-wide-cell-refuses-at-once
kind: issue
title: The pencil's residual, left undecided over a wide cell by its enclosure, answers Unread and refuses at once where a smaller cell holding the node could read it
status: open
opened: 2026-12-17
priority: P3
cost: E
refs: [a-vertex-alone-pair-both-read-on-through-the-vertex-refuses, the-bare-embedding-question-is-asked-without-the-bodys-point-ties]
---


## Finding

Found by the §5 sweep of `embedchart/lens-exits` (PR 9552). That PR made
the pencil split rather than refuse where a plane's side is undecided
over a wide cell (`Unsided::Undecided`, `crates/topo/src/injective.rs`,
`plane_side` and `pencil`). The pencil's residual check is the same shape
and still refuses. It reads `R` over each one-arc presentation's whole
rectangle (`residual.over(q.whole())`), and anything but `Ok(Sign::Zero)`
goes on to the next order, then answers `unread`. That is `Unread`, a
refusal at once, when the cell is not crowded. When `decide` returns
`Err`, the residual is neither within the band nor decided past it. Its
enclosure grows with the rectangle (`|g|·|w| + |m|·|w|²`), so a smaller
cell holding the node may read it within the band. A cell decided past
the band is a true `Unread`: every smaller cell's enclosure is a subset
of it.

The fix is the same one PR 9552 made for the plane's side: set
`narrower` when `wide` holds and the residual is undecided
(`within.iter().any(Result::is_err)`). It splits and never certifies,
so it is sound. PR 9552 wrote it and then took it out, because no row
reaches it.

## What was tried

The probe asked `injective::certify_pair_in` over the lens of
`node_lens` (`crates/topo/src/node_lens.rs`). It ran at `θ` of 0.5,
π/4 and π/2, with `δ` (B's radius moved) of 0 and ε/4, in all 16
quadrant pairs of corner-anchored cells reaching 0.01 to 1.5 of the
radius: 672 cells in all. Each was asked with the treatment and without
it. No outcome differed. `δ = ε` does not build the fixture
(`DescriptionUncertified`, `carrier_on_surface_2`). A row needs carriers
moved just inside the band, so that `R` stays in the band at the node,
and a cell wide enough that `R`'s enclosure straddles the band's edge
while the cell reaches no other boundary.

## What closing needs

A pencil row that is red without the treatment, as PR 9552's
`a_plane_side_undecided_over_a_wide_cell_splits_the_lens` is for the
plane's side, and then the treatment with its mutant.
