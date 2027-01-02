---
id: no-row-holds-a-closing-link-that-only-narrowing-shows
kind: issue
title: No row goes red where a closed chain's closing link asks the enclosures only as they were found
status: open
opened: 2027-01-02
priority: P4
cost: E
---

Found in PR 11627's review, where main's closing link
(`ssi::one_arc::one_arc_r3`, the last box of a closed chain to its first)
met that PR's narrowing.

Every link of an ℝ³ chain is asked of the crossings as the walk found them,
and then narrowed. `a_link_shown_only_by_narrowing_is_shown_by_what_meets_the_other_box`
goes red where a link between neighbours is not asked the second time. No row
does for the closing link alone. What such a change would lose is a proof that
stands, and nothing unsound would pass, since a link that is not shown refuses.

## Fix

A row of a closed chain whose first and last boxes overlap in a corner a few
nanometres across, so that neither holds a crossing of the other as found. The
circle of `eight_box_circle` does, begun at the angle 0.3 instead of zero, with
a box to each quadrant's end: cut the first box 1e-9 before the seam and the
last 2e-9 past it, in `x` and in `y`. Assert first that no crossing as found
shows the closing link, and then `Ok(())`. (A draft of this row was written and
not run.)
