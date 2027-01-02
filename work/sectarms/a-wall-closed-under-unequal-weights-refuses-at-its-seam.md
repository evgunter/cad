---
id: a-wall-closed-under-unequal-weights-refuses-at-its-seam
kind: issue
title: A spline wall that closes with other weights on its last row is read as open, and a crossing at its seam refuses
status: open
opened: 2026-12-26
priority: P2
---

Found by the review of PR 10909.

`ClosedIn::of` (`crates/geom-brep/src/curve_face/spline_face.rs`) calls a
channel closed where the net's two end rows lie on one another within the band
and carry the same weights. A wall whose end rows differ in weight alone is read
as open, so a crossing on its seam or beside it refuses
`Unsettled(Floor)`, at any tolerance.

Where the weights of one row are the other's times one number, the two rows are
one curve at one speed and the wall closes. Where they are not, the rows are two
curves, or one at two speeds, and what the wall does at its seam has to be read
off the curves. `a-tube-whose-ends-are-one-curve-on-two-nets-reads-as-open` is
the same question of the chart's periods.

**Four readers ask whether a net closes, and not by one rule.** Weights ought to
agree as points do, by how far the wall moves:

- `pcurve_cache::spline_net_closes`, with `chart_cover`'s `turn_across` and
  `dihedral_side`'s `one_normal`, by the bound of `sides_apart`, which charges
  weights out of proportion as a length (PR 11332);
- `ClosedIn::of`, above, by the weights being the same;
- `dihedral_side::one_plane_across_seam`, for an edge on the seam between two
  faces of one wall (PR 11649), by each end's row holding the edge
  (`PcurveCache::certify`), which takes two rows whose weights agree bit for bit up
  to one factor. A wall whose ends' weights are an ulp out of proportion refuses
  there, though its ends are one to far less than ε.

No kernel door was seen to build either wall.

## Done when

A wall whose end rows' weights are proportional is read across its seam, with a
row for a crossing there, and every reader above asks one rule.
