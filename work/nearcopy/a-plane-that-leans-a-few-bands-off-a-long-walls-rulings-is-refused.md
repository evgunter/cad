---
id: a-plane-that-leans-a-few-bands-off-a-long-walls-rulings-is-refused
kind: issue
title: A plane that runs nearly along the rulings of a cylinder or a cone is refused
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

**Which leans.** Measured by the review of PR 11757, on the grooved rod in 8 poses
at each lean from 1e-13 to 1e-1. The lower end goes as the band over the wall's
length: at ε = 1e-9 it is 2.5e-10, 2.5e-11 and 2.5e-12 over walls 4, 40 and 400
long. So a short wall has the strip too: the rod 4 long is refused from 2.5e-10,
where main still split it at 1e-9. The upper end is rounding. It goes as about
6e-16 over ε and hardly turns on the length:

| ε | refused up to about | in bands |
|---|---|---|
| 1e-10 | 4e-6 to 6e-6 | 40,000 to 60,000 |
| 1e-9 | 4e-7 to 6e-7 | 400 to 600 |
| 1e-7 | 6e-9, and only over 400 | under 1 |
| 1e-6 | none past the undecided strip | |

**A cone has it too**, where the plane is nearly parallel to one of its rulings.
In the same review, on grooved cones at ε = 1e-9, choosing once for the wall
lost 8 poses and gained 15 of 636 on cones with a flat top, and lost 9 and
gained 23 of 480 on cones with a tip. On one side or the other, each reads
`JoinError::Escalated` on `SectionPoseRead::PlaneConeType`.

That the last strip is rounding is inferred, not traced: a chord's end misses its
vertex by one to a few times the band's zero, about the unit in the last place
over the lean. Moving the plane by `1e-7` changed 26 answers of 960.

**A Boolean has it too, at ordinary leans** (from LATHE, 2026-12-28). A post of
radius 1 and depth 2, leaned by a slope of 1e-3, 2e-3, 3e-3 or 4e-3 and combined
with an upright box whose sides cross its wall: six poses, three operations,
upright and turned, at ε 1.37e-12.

| slope | round post: `CarrierRead::Gap` | post extruded at the lean, its wall elliptic |
|---|---|---|
| 4e-3 | 6 of 36 | 6 of 36 |
| 3e-3 | 9 of 36 | 9 of 36 |
| 2e-3 | 18 of 36 | 18 of 36 |
| 1e-3 | 33 of 36 | 33 of 36 |

From 5e-3 up none does. The section is 1/slope of the radius long or more, and
the foot of a vertex on it, which `CarriedComponent::witness`
(`crates/geom-brep/src/pair_section.rs`) reads to place the vertex, rounds to
that length's last place. One pose of an elliptic wall goes as far as half a
micron: an obround of depth 0.2445 slid by (-6.2e-11, 2.5e-11), whose section is
4e9 m long
(`a-box-cut-of-a-slightly-leaned-post-refuses-its-own-result-at-the-least-tolerance`,
`POSE=12000527`).

**What to build.** A section that is held to the band however little the plane
leans: an arc of such an ellipse over the face stands within the band of a curve
with a small second order, so it need not be read off a centre `1e8` away.

**Done** when every lean splits on that rod and on a grooved cone, and the box
sections above build, or refuses because a rim vertex's side of the plane is in
the band.
