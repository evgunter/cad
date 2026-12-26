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
of 60 leans, and eight of the cylinder.

| `t` | what stops it |
|---|---|
| 0.03 to about 0.2 | `JoinError::Escalated` on `SectionPoseRead::PlaneCylinderParallel`: over the rod, the lean is in band |
| about 0.2 to 1.6, and 16 to 500 | `JoinError::SectionUnresolved` at a chord's end, some `ResultNotAtRest` on a `Pcurve` finding: the section is an ellipse whose own rounding is past the band |
| 1.6 to about 16 | `SplitReduceError::SliverSector`: a rim vertex's side of the plane is in the band |
| from 512 | nothing: every pose splits |

Up to 1.6 the split used to build 64 of these poses, all on the grooved rod, by
cutting each stretch along its own rulings: two curves for the section of one
wall, which `[one-way.region]` rules out. Neither is the section of both. The
rulings of one stretch are off by more than the band at the other, and the
kernel holds no curve that is not. The leaned cylinder lost none there. The strips
above 1.6 were refused before that too.

That the last strip is rounding is inferred, not traced: a chord's end misses its
vertex by one to a few times the band's zero, about the unit in the last place
over the lean. Moving the plane by `1e-7` changed 26 answers of 960.

**What to build.** A section that is held to the band however little the plane
leans: an arc of such an ellipse over the face stands within the band of a curve
with a small second order, so it need not be read off a centre `1e8` away.

**Done** when every lean up to 512 zeros splits on that rod, or refuses because
a rim vertex's side of the plane is in the band.
