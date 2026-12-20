---
id: a-cell-off-its-face-beside-a-curve-is-kept-and-the-distance-split-reads-its-rectangle
kind: issue
title: A cell off its face beside a curved edge it does not meet is kept by the region test, and the distance split reads its whole rectangle, so two faces across a curve tangent to a window line part at no depth by distance
status: open
opened: 2026-12-02
---


## Finding

Found by EMBEDCORNER's lane `embedcorner/drum-rounding` (2026-12-02),
tracing the radius-0.7 ring drum (`ring_drum` in
`crates/sweep/tests/self_intersection_proves_injectivity.rs`) with the
walk read on past its first refusal (measure branch
`embedcorner/drum-rounding-measure`, `TMP_READON`, `TMP_DRUM`).

Before that lane's fix, 480 pairs of the disc `1v3` and the annulus
`2v1` refused at depth 40. 312 were `departure` splits (the annulus's
cell `Local`, the presentation defect that lane fixed). The other 168
were the distance split's `Budget(Depth)` in `Bound::pair`
(`crates/topo/src/clearance.rs`), the walk's first refusal and so the
verdict. Their shape:

- the disc's cell `u ∈ (−0.35000000000000003, −0.3493)` lies along
  its window's side, which is tangent to the ring at `(−0.35, 0)`; in
  96 of the 168 the ring passes beside it `2.8e−4` to `3.6e−4` away,
  so the cell holds none of the disc. Its ball reaches the ring, so
  `cell_region` (`crates/topo/src/cell_region.rs`, ball-clear or
  `Undecided`) keeps it;
- the annulus's cell lies a rounding across the window's side, its
  ball clear of the ring (`Near::of` empty, so no certificate is
  asked);
- `separation` of the two rectangles' enclosures is `[0, 3e−3]`: the
  rectangles abut across `u = −0.35`, and no split narrows that.

A pair like this is parted only once the disc's cell is small enough
for its ball to clear the ring. Near the tangent point that gap is
`v²/2r`, which the depth floor does not reach.

## Why it does not show today

After that lane's fix (`graph_read` reads the run nearest the cell),
the ancestors of all 168 pairs certify by departure while both cells
are still near the ring. So these pairs are never made, and the drum
and its family hold. Any pair whose near ancestor does not certify (a
vertex, a corner the presentations do not read) and that leaves
children like these meets the same exit again.

## What a fix needs

A cell that the face's one near curved edge passes beside, with the
cell on the non-face side (a graph reading over the cell's columns, as
`present_curved` does), should be decided outside its face before the
distance test. That is either a region verdict sharper than the ball
(`cell_region` is CHARTTAIL's ground), or the walk asking for a
`Vacuous` presentation of a kept cell. Not built: no measured body
refuses here today.

## 2026-12-20: a measured body did refuse here

From `embed/share-nothing-parts` (main `faae27bf1b`, gate `test` env,
`f64`, ε = 1e-9). The box corner leaning square
(`band_turn_overrun_fillet_model`) refused `Budget { Depth 40 }` at
`6v1` against `9v1`, in both fillet orders. Every refusing cell of the
fillet cylinder `9v1` lay past its trim (`u > π/2`), abutting its
ruling `21v1`, so `cell_region`'s ball test kept it undecided. A probe
deciding those cells outside made main's walk read the whole body
Embedded (587 ms).

That body is now parted by its window, not by a sharper region
verdict: `9v1`'s window was its whole turn because its loop holds an
ellipse image, and the loop's side is now read over curved images,
enclosed piece by piece (`bounded_side_loops`, `crates/topo/src/cover.rs`;
`work/embed/two-faces-sharing-nothing-52-bands-apart-across-a-sliver-arc-are-not-parted-by-the-cell-walk.md`).
A cell off its face beside a curved edge, inside its window, is still
kept as this row says.
