---
id: a-wall-of-several-spans-has-no-width-read-beside-a-turn
kind: issue
title: How far a wall leaves an edge is read only where the wall runs along it in one straight span, so other pairs refuse leans of a few bands that part them by nothing
status: closed
priority: P4
opened: 2026-12-29
cost: M
closed: 2026-12-30
pr: 12269
branch: loftmatch/loft-tip
---

Met by the review of PR 12204.

`WedgeWalk::changes` (`crates/geom-brep/src/edge_wedge/change.rs`) leaves out what may be a change where it is decided to be within the band by one of two lengths, and the second is how far the faces part there over the narrower one's width. That width is read by `reach_over` (`crates/geom-brep/src/contact/change.rs`), which answers for a chart that runs along the edge in one straight span, as a loft's slab wall does, and `None` for any other. So a pair of walls on several knot spans, or along a curved edge, is asked only for its lean at the crease's reach, and a lean between ε and ten times it refuses, however narrow the wall is there.

Of about 4000 pairs drawn at 1e-6 by `drawn` (`crates/geom-brep/src/contact/two_walls_rows.rs`), 129 to 144 were newly refused that main read rightly (the review's count, at 611e5595b7f). They are synthetic, with breakpoints a fraction of ε to 50 ε apart. No loft has shown it.

A bound span by span would do: over one Bezier span a row's point is a mean of its control points, and each is no farther from the edge than the hull of the edge's own control points there.

## Closed

PR 12269. A loft to a point at v-degree 2 did show it: the smooth joint of two
arcs runs into the point, where each wall is a rounding wide and leans any way, and
the loft refused as `TurnUndecided`. The width is now read span by span at any degree
along the edge. A piece at a wall's point is halved until the wall there is within the
band. Held by `a_wall_that_comes_to_a_point_is_read_to_narrow_there` and
`a_smooth_joint_runs_on_to_a_walls_point` in `change.rs`, and by
`crates/sweep/tests/a_loft_ends_at_a_point.rs`. An arc rim is left
(`work/loftmatch/a-wall-along-an-arc-rim-has-no-width-read-beside-a-turn.md`).
