---
id: an-opposed-pair-on-one-plane-has-no-separation-reading
kind: issue
title: Two opposed faces on one plane whose area neither door reads are not asked whether they stand apart
status: open
opened: 2026-12-25
priority: P2
cost: E
---


From the review of PR 11047. `aligned_area` (`crates/topo/src/census.rs`) asks
the separation reading (`faces_stand_apart`) where neither the region door nor the
faces' own reading says whether two faces on one plane share an area.
`opposed_area`, the same question of two faces that face opposite ways, does
not: it answers `OpposedArea::Unread`.

So a pair on one plane at the nominal could be named unread there, and be
clear over the box, where the two stand on two planes or none and
`stand_clear` answers. The two records would then differ, and the drive would
refuse the leaf.

**No pose is known.** One test of topo's and editor-core's `ci` sets comes to
that refusal, `a_posed_brick_a_zero_width_short_of_a_prisms_wall_is_read`, and
its two faces are not apart. An elliptic cap, whose boundary the faces' own
reading does not read, has walls that the kernel does not build yet. A cap
with a spline edge was not tried.

**Done** when `opposed_area` asks `stand_clear` or the separation reading last,
with a row for a pose that comes there with its faces apart.
