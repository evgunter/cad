---
id: a-meeting-does-not-say-how-far-its-stretch-runs
kind: issue
title: A meeting does not say how far it runs where no end of either span is in its stretch
status: open
opened: 2026-12-24
priority: P2
cost: H
---

Found by the seg differential (`crates/profile/tests/common/plane_differential.rs`), `seg` being `profile::seg`'s pair reader.

C5 (`crates/geom-brep/README.md`, "Two curves") calls a meeting *a point, for a
crossing or a touch, or a longer run*, and decides *whether the curves cross
there* once, with the meeting. The plane instance answers one point for two
kinds of pair where that is not the whole answer. `seg` is right on both.

**1. An overlap is read as one meeting.** Two lines a hair apart in angle, one
lying along the other for 1.2e-8 to 3.8e-5 m within 1 ε: `seg` says overlap,
the instance says one point. 186 such pairs in 49,219 (163 at `f64`, 23 at
`Interval`).

`line_line` takes the two for one line only where every end of each whole span
is within the zero of the other's line; else the angle decides, and it reads a
crossing.

**A leg folded back so that its far end is within the zero of the one before it
is said**: that end is in the meeting's `took_in`
(`a_line_folded_back_along_its_neighbour_is_not_the_joint_alone`). What is not
said is a run that stops short of either's end, two legs that lie within ε for a
while and then part.

**2. A crossing inside a meeting is told.** Two arcs that meet at a vertex in a
cusp, on circles that nearly touch from inside, run within ε of each other for
0.03 to 0.33 m and cross in it. `seg` reads the crossing at its place. The pose
offers that crossing beside the joint, and the pair refuses, or its meeting names
the crossing in `took_in`
(`crates/geom-brep/src/curve_pair/pose.rs`, "A root at a found meeting").
Validation's pass excuses a shared vertex whose meeting took in a crossing, since the two
are certified within the zero of each other all the way to it, and refuses one that took
in an end or a touch (`crates/profile/src/meeting.rs`, `read`).

## Who is wrong because of what is left

The pose: two legs leave a shared vertex, lie within ε of each other for a decided
length, and part on the same side. There is a sliver and no crossing. **A pass that
excuses the vertex where `took_in` is empty accepts that pair** (PR 10614, for an
ellipse arc's pairs), and nothing in the meeting tells it that there was a run.

**`profile::seg` accepts most of them as well, on lines and circles, and not all.**
Over 80,000 drawn joints (half the reach fuzz's `joint`, half legs within 0.1 rad
of tangent), each read by `validate::judge_pair` and by the instance, and judged
by neither (the leg's height over its neighbour at 4,000 places). Taken at 929b0f5a22,
before a corner answered only for a root within the band of it:

| the joint, of those that the instance excuses | `seg` excuses | `seg` refuses |
|---|---|---|
| the two within ε for more than 1e-5 m from the joint | 20,087 | 2,200 |
| for less | 16,429 | 1,089 |

- So the instance is laxer than `seg` on 3,289. Of the 2,200 with a run, `seg` reads
  1,483 as a tangent contact beside the joint, 59 as not simple, and escalates on 658.
- **What still crosses beside the joint and is excused is a touch, most of all.** The
  two pass each other by less than the zero, and their crossings are within the zero of
  the flatter one's tangent. In a second reading of PR 10651 some 6,000 of 9,635 excused
  corners that cross more than 10 ε off were that, the farthest 27 mm from its corner,
  on an arc of 636 m at ε 1e-6. C5 says that a touch is the meeting, and `seg` calls none
  of them a crossing. **They change sides inside the stretch, so "Owed" below would
  refuse them**: whoever builds it settles that first.
- The rest are the joint's own root, and crossings within the bound on the rounding of the
  stored numbers (`stored_apart` in `crates/profile/tests/common/plane_differential.rs`).
- The other way, 20 that `seg` excuses, and that the instance did before `took_in`,
  name more now: 19 legs that lie within ε of the neighbour's carrier all along,
  and one leg with a crossing 2e-6 m from the joint.

One that `seg` refuses and the instance excuses, at ε 1e-9:

```
Arc centre (0, 0) radius 3.122893100992053 from -1 through 1
Line (3.122893100992053, 0) to (3.1229136092147933, -0.7845986336727047)
```

The line goes back beside the arc, turned 2.6e-5 rad away from its tangent. The two
are within ε for 3.2e-5 m and then part, with no crossing. `seg` escalates on
`Gate::CarrierLineCircle`: it reads the whole line against the whole circle first, and
the line cuts the circle 1.07e-9 m deep, just past ε, at a place that is on neither
segment. So its refusal is of the carriers and not of the sliver.

Nothing gets laxer while lines and circles are read by `seg`. It matters when they
move onto the instance, and
`profile-validation-reads-its-pairs-through-the-plane-instance` has to say then
whether a sliver passes. `a_joint_that_the_instance_excuses_has_no_crossing_but_its_own`
(`crates/profile/src/plane_differential.rs`) holds that nothing excused crosses but
as above.

## Owed

A meeting says how far it runs, and whether the two spans change sides inside
it. At a shared end that is the side by the joint against the side where the
spans first stand clear:

- the same: the cusp validates, as
  `a_tangent_cusp_on_near_concentric_carriers_validates_its_long_stretch` does;
- different: they cross inside it. Where they part by no more than ε before that it is the
  corner's own, and validates (`profile::meeting::read`); else it is refused as a crossing;
- not decided: it says so, and that refuses.

`Parting` (PR 10332) may already hold the second half, its ends and sides. The
side at the joint is `judge_joints`' reading today, and there must not be two:
one asks the other.

**Closes when** a meeting says how far it runs, on which side of each other the
two are at its ends, and a leg that lies along the one before it for a while is
refused by its own pair.
