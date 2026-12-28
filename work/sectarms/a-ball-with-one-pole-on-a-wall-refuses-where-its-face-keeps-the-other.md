---
id: a-ball-with-one-pole-on-a-wall-refuses-where-its-face-keeps-the-other
kind: issue
title: A ball with one pole on a wall and the other inside the host refuses three of its six operations, since its kept face's one loop passes both poles
status: closed
opened: 2026-12-26
closed: 2026-12-28
pr: 10689
priority: P1
cost: M
---

Found by the review of PR 10689 (2026-12-26), at 1e-9. The ball's pole is on
the wall at `p` and its centre at `p − r·d`:

| host | r | pole direction `d` | `p` |
|---|---|---|---|
| the unit post about `y` | 0.2 | (0.3, 0.2, 0.93), normalised | (1, 0, 0) |
| the prism's flat spline wall | 0.25 | (0.6, 0.8, 0) | (0, 1, 1) |
| the barrel to 1.25 | 0.2 | (0.5, 0.5, 0.7), normalised | (1.25, 0, 0.5) |

`host ∩ ball`, `ball ∩ host` and `host ∖ ball` refuse, `CurvedSideUnread { why:
BothPoles }`. The other three build, and measure and mesh right. At that PR's head
`18dbb632ef0`, before it took main's PR 11204, all six built right.

**Cause, by reading.** The ball's face that is kept holds the far pole, which
its loop reaches along the ball's seam and leaves by it again, and the section
passes the near one. `face_side` (`crates/topo/src/spline_trim.rs`) reads no
side off a single loop that passes both poles.
[[a-ball-drilled-through-its-seam-less-a-wedge-over-both-poles-refuses-since-check-6-reads-its-side]]
is the same refusal on another shape, and what it proposes, to leave out the
edges that the face has on both sides, would leave this loop at the near pole
alone.

## Closed: main's PR 11362 reads such a face

Check 6 reads a face through both poles by its surface cycles since then. The
flat wall's pose builds in every operation and order, at its volume, and
meshes: `a_ball_with_one_pole_on_a_flat_spline_wall_builds`
(`crates/sweep/tests/a_rod_through_a_lofted_wall.rs`). The other two poses of
the table were not run again.
