---
id: two-tori-about-one-axis-claim-nothing-of-their-shared-rim
kind: issue
title: Two tori about one axis that touch along a rim claim nothing of it, so an ogee's shoulder leaves 6 to 10 readings open or refuses
status: open
opened: 2026-12-25
priority: P1
cost: M
---

**Found by the review of PR 11116**, which reads an edge at a junction against the rim where
the two surfaces turn about one axis, since they then meet there and nowhere else
(`meet_at_the_rim_alone`, `crates/topo/src/boolean/mod.rs`).

The argument covers two tori: each is a circle turned about the axis, and two circles that
touch, touch once. The pose reading has no such pair (`coaxial_arm`,
`crates/geom-brep/src/pair_section.rs`), so nothing is claimed.

**What it costs.** A barrel's shoulder under a bell, an ogee, glues a junction that claims no
more than the rim. Its unions build with 6 to 10 readings open, or refuse
`CurvedPierceEscalated` or `JunctionEndUnread`. The poses are the family `wall` with `barrel` or
`waist` below and `shoulder` or `bell` above, in `probes/review-one-circle/one_circle.rs` on
`review/one-circle` (a82762f9f8).

**To do**: a pose for two ring tori about one axis whose tubes touch along a circle, inside or
outside, and its arm. Two tubes that only cross, or that share the circle at a corner, are none.

**Closes when** an ogee's unions leave nothing of the junction open.

## Read 2026-12-26 (nothing run)

Is a pose for two coaxial tori still to be written? No: `TorusTorusPose::decide`
(`crates/geom-brep/src/pair_section/torus.rs`) already reads it. A coaxial pair gets
`TtStance::Coaxial`, whose `tube` is the first `Zero` of `TorusPairRead::TubeReach` (touching
outside) and `TorusPairRead::TubeNest` (touching inside), so both cases are told from a crossing.
What is missing is after it: `coaxial_arm` (`crates/geom-brep/src/pair_section.rs`) has no
torus and torus entry, and `TorusTorusPose` has neither `tangent_parallel` nor `tangent_margin`,
which the sphere and torus pose and the cylinder and torus pose in the same file both have.
The next step is those two methods and a `CoaxialArm::TorusTorus` in `coaxial_tangent`.
`meet_at_the_rim_alone` takes any pair that `coaxial_circle` answers.
`parting` there divides by the difference of the two tube radii, so equal tubes touching
outside need a look before that number is used.
