# Scratch: variants for the designers

This directory holds patches for the designers to read; none of them is part of the change. It
comes out before the PR is opened. Each patch applies on top of this branch's round-5 commit.

- `corner-readings-line-cut.diff`: form B. Before it halves a cell, the walk cuts on a stored
  line's bound (both bounds of a wide one) when the bound lies strictly inside the cell and the
  line's edge reaches the cell.
- `line-cut-and-side-of-cell.diff`: form B plus the side-of-cell extension. A coordinate-line wall
  that lies on the cell's own side, with neither of its ends in the cell, is dropped from the
  curved readings' walls.
- `narrow-cut.diff`: designer A's cut. Where there is no corner cut and no shared cut, the walk
  cuts at the stored exact-point line of the split axis nearest the cell's middle, strictly inside
  the middle half.
- `variant-c-vacuous-few-ulps.diff`: main's `few_ulps` touch kept in `vacuous` alone.
