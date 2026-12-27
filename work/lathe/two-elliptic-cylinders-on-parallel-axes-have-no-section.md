---
id: two-elliptic-cylinders-on-parallel-axes-have-no-section
kind: issue
title: Two cylinders on parallel axes, one of them elliptic, that touch along a ruling have no name for it, so two posts leaned one way that touch do not combine
status: open
opened: 2026-12-24
priority: P1
cost: M
refs: [a-round-edge-that-meets-an-elliptic-cylinder-has-no-roots, an-elliptic-cylinder-has-no-section-with-a-curved-surface]
---

Cut from `a-boolean-cuts-no-elliptic-cylinder-wall` and
`an-elliptic-cylinder-has-no-section-with-a-curved-surface` on 2026-12-24.

**Two walls ruled along one vector meet in rulings**, through the common points
of their sections, and the pair lists them (`CcStance::Abreast`,
`crates/geom-brep/src/pair_section/abreast.rs`). The count is the certified
walk's along the one section on the other wall; two posts leaned one way, one
through the other's flank, inside it, about it and clear of it, combine in all
four ways, and with a bore
(`crates/sweep/tests/two_walls_leaned_one_way_combine.rs`).

*Not yet*: a touch has no ruling listed. The walk leaves the stretch about a
double root unread, so the pose refuses by name
(`CcDecision::ParallelTurn`), also where two other rulings stand beside the touch.
Two round walls that touch list the tangent ruling. So two leaned posts that touch
from outside refuse in all four ways (`FallbackExtentUnsupported`), and so does
one that touches the other from inside and ends within it, where two upright ones
combine. One that touches from inside and runs past both caps combines as its
upright twin.

## The poses

Two posts leaned along `LEAN` (`a_plane_splits_a_leaned_wall.rs`), the first of
radius 1 at the origin over the heights 0 to 2, the second of radius 0.5
(`two_leaned_posts_that_touch_combine_right_or_refuse`, same file as above):

| second at | its heights | touches | leaned | upright |
|---|---|---|---|---|
| 1.5, 0 | −0.5 to 2.5 | from outside | all four refuse | all four build |
| 1.5, 0 | 0.6 to 1.4 | from outside | all four refuse | all four build |
| 0.5, 0 | −0.5 to 2.5 | from inside | all four build | all four build |
| 0.5, 0 | 0.6 to 1.4 | from inside | all four refuse | all four build |

## What is there, and what is missing

The door that states a tangent line reads this pair already
(`elliptic_walls_locus`, `crates/geom-brep/src/locus.rs`): it meets the two
sections (`curve_pair::meet`) and tells a touch from a crossing by the walls'
angle. The section value does not: `abreast::rulings` returns `Pinched` at the
first stretch the walk leaves unread, so the no-crossings path has no section to
certify. It wants

- the touch's point and its margin out of `abreast::rulings`, beside the
  crossings, placed at `f64`, at a dual and at an enclosure;
- a stance that holds it, `CylinderCylinderPose::tangency` naming it, and the
  tangent ruling listed (`NoCarrier::Tangent`), as `ParallelSection::Tangent`
  is for two round walls;
- a word on `tangent_parallel` and its readers in `topo`
  (`section_cert::lone_tangent_parallel`, `ops::Exempt::NoCrossings`), which
  read a round pair's lone tangent parallel. Whether a leaned pair needs them
  is not read.

A touch beside two crossings is not one of the poses above, and
`elliptic_walls_locus` refuses it by name as well.

## Done when

Two leaned posts along one vector that touch, from outside, from inside and
beside two crossings, answer what two round ones do that touch so.
