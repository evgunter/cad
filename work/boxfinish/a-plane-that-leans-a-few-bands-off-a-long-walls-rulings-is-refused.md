---
id: a-plane-that-leans-a-few-bands-off-a-long-walls-rulings-is-refused
kind: issue
title: A plane that leans a few hundred bands off a long wall's rulings is refused
status: open
opened: 2026-12-25
priority: P2
---


Measured at eps 1e-9 on a rod of radius 1 and length 40, less a groove that
leaves 0.5 of its wall at each end
(`crates/sweep/tests/a_wall_in_two_stretches_is_cut_as_one.rs`), and on a
cylinder with a leaned top. The plane passes 0 to 0.9 off the axis and leans off
it by a sine of `t` times the band's zero. Eight poses of the grooved rod at each
of 60 leans. The split before it held one conic for a wall refuses the same
strip.

| `t` | what stops it |
|---|---|
| 1.6 to about 16 | `SplitReduceError::SliverSector`: a rim vertex's side of the plane is in the band |
| about 16 to 500 | `JoinError::SectionUnresolved` at `EndpointStart` or `EndpointEnd`, some `ResultNotAtRest` on a `Pcurve` finding |
| from 512 | nothing: every pose splits |

The first is a reading the pose leaves open. The second looks like rounding, and
is inferred, not traced: the section is an ellipse with a semi-major axis of one
over the lean, up to `1e8`, and a chord's end misses its vertex by one to a few
times the band's zero, which is about the unit in the last place over the lean.
Moving the plane by `1e-7` changes which poses of that strip split: of 960
poses, 26 changed their answer.

**What to build.** A section that is held to the band however little the plane
leans: an arc of such an ellipse over the face stands within the band of a curve
with a small second order, so it need not be read off a centre `1e8` away.

**Done** when every lean from 16 to 512 zeros splits on that rod, or refuses
because a reading of the pose is in the band.
