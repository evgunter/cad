---
id: a-split-puts-a-mixed-edges-crossing-on-the-wall-it-grazes
kind: issue
title: A split of an overhang builds with the plane's normal one way and refuses the other, its crossing put on the wall the plane grazes
status: open
opened: 2026-12-26
priority: P2
cost: E
---

A loft of degree 2 at `z = 0, 1, 2` whose section is an overhang, its spline
wall rising from an edge at `y = 0` tangent to that plane and a slanted face
going down from the same edge, split by `y = 0`:

| The plane's normal | Split |
| --- | --- |
| away from the wall | builds, both volumes right |
| toward the wall | `WallSection { Section(Spent(section_search_cells)) }` |

It is the same at ε 1e-6, 1e-9 and 1.37e-12, with the shared edge straight or
curved. The same section extruded as a cylinder builds both ways. The row is
`an_overhangs_split_goes_by_the_planes_normal`
(`crates/sweep/tests/a_plane_tangent_to_a_lofts_wall.rs`). Found by the review
of the split that reads such a wall's side.

## Why

By reading, not traced. At an edge in the plane with one neighbour above and
one below, rule (b) (`crates/topo/src/splitting/rules.rs`, `apply_rule_b`)
sends the entry `Below`, whichever faces flank it. With the wall above, the
class changes across the wall, so the null edge's half is on the wall, and
`crates/topo/src/splitting/wall_runs.rs` `read` asks a wall with a crossing on
it for its section before it asks which side the wall stands on. That section
is the tangency.

## What would cure it

Likely one of: rule (b) sends such an entry to the side of the wall it grazes,
so that the crossing is on the other face; or the run along the shared edge
rides the edge's own curve, as the Boolean's join does. Neither is tried.
