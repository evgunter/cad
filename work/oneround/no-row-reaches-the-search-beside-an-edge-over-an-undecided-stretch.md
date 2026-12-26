---
id: no-row-reaches-the-search-beside-an-edge-over-an-undecided-stretch
kind: issue
title: No row reaches the search beside an unread trim edge over an undecided stretch
status: open
opened: 2026-12-25
priority: P2
cost: E
---

`topo`'s `boolean/face_reading.rs`, `on_the_trim`, reads a face's trim edges in two loops. The first takes
the boundary pass's meetings. The second runs only where the pass left a member unread: it searches beside
each edge, and a point found over an undecided stretch must refuse there too (`Between::Undecided`).

**What was found** (2026-12-25, on PR 11030, with main 043cbbfaedf in it). The row written for the second
loop's refusal, `an_edge_the_search_finds_over_an_undecided_stretch_is_not_passed_over`, rested on the pair
walk running out of budget at `Interval` on a straight spline against a line. It no longer does: the pass
meets both edges and leaves none unread, so the second loop is not entered. With that arm dropped the row
stays green. It is so with that PR's own change switched off as well. Which change to the pair walk ended it
was not looked for.

The row is now `an_edge_over_an_undecided_stretch_is_not_passed_over_at_interval` and holds the first loop.

**Tried, and none leaves an edge unread**: walls of radius 1 to 0.003, chords of 1 to 0.01 of the length,
and a chord known within 1e-4 to 0.4 of the band's zero.

**Done** when a row is red with the second loop's `Between::Undecided` arm dropped, or the arm is shown to
be unreachable and is written so.

