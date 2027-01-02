---
id: a-line-wedge-weighs-a-face-beyond-the-part-beside-the-span
kind: issue
title: A line's wedge weighs a face at its farthest point from the line, also beside a part of the line that the other face does not reach
status: open
opened: 2026-12-29
priority: P1
cost: E
---

`crates/topo/src/wedge_reach.rs` `sheet_run` gives the farthest point of a
planar face from an edge's line, over the whole face. `census::wedge` weighs
the face's sheet at that length. Where the face runs farthest beside another
part of the line than the two solids share, the length is longer than any run
on which the two can meet.

**Example**: two L-plates on the two sides of `x = 0`, 1 tall and 0.02 wide,
each with an arm 1 long and 0.02 tall, one at the seam's foot and one at its
top. The second leans into the first by 12 ε per unit. They lie on each other
over 0.02 alone, where the overlap is 0.24 ε, and the wedges read
`CoincidentWedgesOverlap`. Pinned with that answer in
`census::wedge_run_rows::two_l_plates_with_their_arms_apart_are_read_at_the_arms_run`.

**A short seam that built refuses.** Found by CENSUSREAD's sweep of the lever
(`censusread/leaning-rows`): a seam 0.5 tall, an L beside a wide plate or one
shaped like a gallows, the arms 20 long, the overlap 0.3 or 0.9 ε. Weighed over
the seam's 0.5 it rested; weighed over the arms' 20 it refuses.

The error is on the refusing side: the length is never shorter than the run
that the two share, so no overlap is read as none by it.

What it takes: the farthest point of the face beside the shared span, a
polygon cut to a strip. The cut asks of each corner whether it is beside the
span, which is a decision with a band of its own, so it needs a name in
`census::CensusRead` and a rule for a corner at the strip's edge (the bound
from below leaves an undecided corner out, the bound from above takes it in).
