---
id: a-set-along-a-curved-wall-does-not-see-a-part-that-a-later-cut-shows
kind: issue
title: A selected set of flush edges along a curved wall can stay on one part in silence, where a later cut shows a part of the edge that was hidden before
status: open
opened: 2026-12-29
priority: P2
cost: M
---

Read in the code by the lane on PR 12238, and not run. The planar case is
cured there, and is the row `a_set_of_an_earlier_union` of
`crates/editor-core/tests/a_divided_thing_leaves_its_name.rs`.

**The case.** Two flush bodies have one edge, named for the set of the two
(names README, N2). In the same union a third body hides a part of it. A later
cut takes some of the third body away and shows a part of the edge again. No
name says whose edge that part is: it was hidden from the first, so the union's
table has no row for it, and the cut names it as the seam of its two faces. So
the part that was always there still has the set's name, and a selection of the
whole goes to it without a word.

Between two planes the naming sees it, since the two walls meet in one line
(`names/shared_lines.rs`, `SharedLines::along`). Two walls of which one is
curved can meet in several lines, as a half disc's flat and round walls do, so
there the walls alone would give ends to an edge that shares nothing.

**What would do**: read whether the other edge lies on the set edge's carrier,
as the union does for its members' edges (`Flush`). Make a red row first: two
half discs end to end, a post against one of the upright edges, and a cut
through the post.
