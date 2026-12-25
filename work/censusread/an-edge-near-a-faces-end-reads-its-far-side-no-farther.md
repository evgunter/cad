---
id: an-edge-near-a-faces-end-reads-its-far-side-no-farther
kind: issue
title: A ruled wall's crossing is read no farther out than the other face's nearest end, on either side of the edge
status: open
opened: 2026-12-25
priority: P3
cost: E
---

Found by the review of PR 11035. The refusal is safe: no verdict is wrong.

## What

`census::touch_reading` reads a line edge on a cylinder's or cone's ruling,
lying in a planar face `F`, for a crossing no farther out than half
`Link::filled`, the radius about the point that `F` fills. That is one
radius for the whole face. Where the edge runs near one end of `F`, the
near end holds in the reading on the far side as well, though `F` runs on
there.

So a rod of 0.2 sunk in a block, its seam in the block's top and a hair
from the top's side, reads undecided: each side's point is within the
band of the top. With the seam off the top the same two are found to
overlap.

## Probe

`off_centre_seams` in `crates/sweep/review/rv.rs`, on the branch
`censusread/ruled-edge-sides-review-probe`: a block 1 wide on one side of
the seam and `w1` on the other, `w1` from 1 to 1e-5, at four turns.

## Direction

Give each ruled face the fill of `F` on its own side of the edge, the
distance from the point to `F`'s boundary in that half-plane. The argument
(`crates/topo/src/link/README.md`, the chord reading) asks for `F` over the
arc alone, so it holds as it is. `chord_on_edge` would take the fill for
each face that it reads, and `rest::judge` would have to confirm the
crossing within that side's radius, where today it has one ball for the
link.
