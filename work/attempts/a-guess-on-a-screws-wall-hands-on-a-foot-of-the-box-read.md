---
id: a-guess-on-a-screws-wall-hands-on-a-foot-of-the-box-read
kind: issue
title: A point on a screw's wall is found by a guess at a member and by a walk over a box, so such a box never certifies
status: open
opened: 2026-12-29
priority: P2
cost: M
---

`spline_region::read` on a screw's wall guesses the nearest point of the query's own row
(`nearest_on_row`), and where that is a foot in the trim it hands it on. The rows are told from the
point's height by `geom_brep::screw_stand::screw_rows_near`, which answers only where every number it
reads is a point. So **a member guesses and a box about a moving point does not**: it walks every cell
of the wall. The two can end otherwise:

- a member's guess is in the trim, and is another foot than the walk's;
- a member's guess is in band of the trim's edge, and refuses, where the walk comes to a foot clear of
  it. Seen by the review of PR 12305 at three ε, and at the public door
  (`topo::point_in_solid_of`).

**So the box leaves such an answer open** (`Tried::guessed`), in the trim and out of it, and no split
settles it: a narrower box does not guess either. Nothing that asks where a moving point lies on a
screw's wall can certify. It could not before either: the walk's cells stayed open.

**Where the point and the wall stand still over a box**, the box guesses, on the middle values, which
are the members' own there.

**Priority**: nothing certifies wrongly by it since the box says so. It is P2 because a document with
a screw's wall that a moving point meets cannot certify at all.

**Done when** a box about a moving point finds its foot as each of its members does, by one reader:
the rows over the point's whole height, and a guess that every member makes, or none.

The row is `sweep`'s `a_box_about_a_point_on_a_screws_wall_is_open_where_its_members_guess`.
