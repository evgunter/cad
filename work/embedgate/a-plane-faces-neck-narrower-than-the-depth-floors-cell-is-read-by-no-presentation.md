---
id: a-plane-faces-neck-narrower-than-the-depth-floors-cell-is-read-by-no-presentation
kind: issue
title: A valid plane face's neck of 64 eps, between a shared line edge and an unshared corner, is narrower than any cell above the depth floor and refuses Departure
status: open
opened: 2026-12-23
priority: P1
cost: H
---

## Finding

`topo::all a_reflex_corner_pierced_through_a_plate`, both `a_reflex_corner_whose_two_pieces_…` tests, at `δ = ±64ε`, on `embedgate/merge-main` `eb80d42a8`. Face `1v1` against `10v5` (`L ∪ P`-side B: `12v5`), shared edge `28v3`, a line that passes `6.4e-8` from the unshared corner of `15v1` and `16v1` at `10v1`. The other face has the same neck at its own unshared corner. Each cell at the neck holds the corner and the shared edge, three line edges of which none joins the other two, and `present_plane`'s three-edge arm answers `Local`. The smallest cell at `DEFAULT_MAX_CELL_DEPTH` 40 is about `1.9e-6` wide, so no cell parts the two.

Measured by moving the gate's depth alone: both tests refuse at 44 and 48, and pass at 52, 56 and 60. `sweep::all band_mixed_corner_odd_plus_one::a_short_odd_or_pair_edge…` moves with them; its shape is `a-plane-cell-at-a-notchs-end-holding-a-convex-corner-and-its-short-edges-reflex-far-corner-is-read-by-no-presentation`.

## Next

A design fork: a deeper floor (a recorded run dial, and its cost on refused bodies is not measured), or a presentation of the neck in one cell.
