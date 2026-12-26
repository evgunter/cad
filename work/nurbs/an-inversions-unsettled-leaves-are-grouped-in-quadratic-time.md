---
id: an-inversions-unsettled-leaves-are-grouped-in-quadratic-time
kind: issue
title: NurbsSurface::invert_within groups its surviving leaves by testing every pair: some 32,000 leaves at the cell budget, so about a billion list visits where one leaf is unsettled
status: open
opened: 2026-12-25
priority: P4
cost: E
---

Found by inspection in a code-quality scan. The counts below are read
from the loop bounds; no inversion was timed, and no wall in the tree is
known to reach them.

## What

`NurbsSurface::invert_within` (`crates/geom/src/surfaces/inversion.rs`)
ends in `unanswered(&leaves, &out.feet)`, which groups the surviving
leaves into patches that touch. It grows each patch by a flood fill whose
every popped leaf scans the whole list
(`for j in 0..leaves.len()`), so the grouping is quadratic in the leaves
whatever the patches are. Each popped leaf also tests every foot
(`holds_a_foot`).

The list is bounded only by `INVERT_MAX_CELLS` (`1 << 16`), which counts
the cells kept on the way down as well. A binary subdivision has about
half its nodes as leaves, so an inversion just inside the budget can end
with some 32,000 leaves, and the grouping then visits about 10^9 list
entries after the subdivision's own work is done. A leaf already in a patch
is passed over by one compare, so at most about half of the visits test two
rectangles.

It returns at once where every leaf is settled, so the cost falls only on
an inversion with at least one leaf that Newton did not settle from: a
point near a stretch of wall at almost constant distance, such as one
near a centre of curvature.

`crates/geom-brep/src/carrier_image.rs` calls `invert_within` once for
each point of a carrier that it reads, so the cost would repeat.

## A fix

Keep the answer and lose the pairs: sort the leaves by their low `u` and
sweep, joining touching ones in a union-find, or grow patches only from
the unsettled leaves and stop each at its first foot. The second is the
smaller edit and leaves the worst case (no foot in a large patch)
quadratic. The unit rows beside `unanswered` pin which leaves are
reported and hold for either.
