---
id: a-square-end-refuses-where-a-seam-slides-past-a-corner
kind: issue
title: A square end refuses where a round wall's seam slides past a corner of the opening
status: open
opened: 2026-12-29
priority: P2
refs: [a-wall-does-not-end-square-at-an-opening]
---


## What

A seam of a round wall keeps its own angle as the wall moves in, and a corner
of the opening does not. Where the two pass each other, the hollow's face at
the opening has other corners than the opened face: one of its edges is two of
the opened face's, or a part of one. The square cut reads at each edge of the
hollow's face what it read at the same edge of the opened one
(`Ends` in `crates/topo/src/shell/square.rs`), so it has no reading there. It
refuses `NoSquareEnd`, with `SquareEndBar::Slid`.

It does so only where the mouth narrows somewhere on that opening. Where every
wall stands upright, no end is cut, and the opening builds. So does the flat
mode, always.

The part: a round bar of radius 1 with a 45° chamfer at one end that takes the
end from `y = 0.6` out, a wall of 0.1, and the bar's seam at 36.45°. The
chamfer's corner is at 36.87° on the bar and at 36.02° on the hollow.
`a_seam_that_slides_past_a_corner_of_a_narrowing_mouth_refuses`
(`crates/sweep/tests/shell_square_ends.rs`) pins the refusal, and that the
same bar opens with its seam elsewhere. The window is narrow: 0.85° of the
circle here, at each corner.

## Owed

The ends read by the map that the move returns (`MovedCells`), as the rim's
rows are: an edge of the hollow that is a part of an opened face's edge has
that edge's end, and one that is two of them has two ends that are one.
