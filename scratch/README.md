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

- `probe-3a-3b-turn-slack.diff`: round 9's probes on round 5 (d9d5c78ce),
  each forced on: 3a (a held end is the line's stored value, in the
  extent at a met corner and at the window's end), 3b (at a seam, the
  window end is the hull of the copies' stored values brought to one
  sheet; the copies found within 8 ulps, a probe-only identification),
  the guard keeping a window the walk takes a whole turn wide, and main's
  two slacks (vacuous `few_ulps`, the cover's `inward`).
