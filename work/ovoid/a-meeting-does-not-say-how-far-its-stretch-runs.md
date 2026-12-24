---
id: a-meeting-does-not-say-how-far-its-stretch-runs
kind: issue
title: A meeting does not say how far it runs, or whether the two spans change sides inside it: a fold and a cusp read as the shared vertex
status: open
opened: 2026-12-24
priority: P0
cost: M
---

Found by the seg differential (`crates/profile/tests/common/plane_differential.rs`), `seg` being `profile::seg`'s pair reader.

C5 (`crates/geom-brep/README.md`, "Two curves") calls a meeting *a point, for a
crossing or a touch, or a longer run*, and decides *whether the curves cross
there* once, with the meeting. The plane instance answers one point for two
kinds of pair where that is not the whole answer. `seg` is right on both.

**1. An overlap is read as one meeting.** Two lines a hair apart in angle, one
lying along the other for 1.2e-8 to 3.8e-5 m within 1 ε: `seg` says overlap,
the instance says one point. 186 such pairs in 49,219 (163 at `f64`, 23 at
`Interval`). At a vertex this is a **folded leg**: a segment that comes back
along the one before it. For folds up to 1e-3 m the instance reads
the shared vertex alone in about four in five.

`line_line` takes the two for one line only where every end of each whole span
is within the zero of the other's line; else the angle decides, and it reads a
crossing.

A loop with a folded leg is refused today by other pairs (24,000 loops of
lines drawn, none got through). That is luck of the neighbours, and
`validate::judge_joints` says that it leaves the retrace to the pair pass:
*"an overlap the simplicity pass has already refused"*.

**A leg folded back so that its far end is within the zero of the one before it
is said**: that end is in the meeting's `joined`
(`a_line_folded_back_along_its_neighbour_is_not_the_joint_alone`). What is not
said is a run that stops short of either's end, two legs that lie within ε for a
while and then part.

**2. A crossing inside a meeting is told.** Two arcs that meet at a vertex in a
cusp, on circles that nearly touch from inside, run within ε of each other for
0.03 to 0.33 m and cross in it. `seg` reads the crossing at its place. The pose
offers that crossing beside the joint, and the pair refuses, or its meeting names
the crossing in `joined`
(`crates/geom-brep/src/curve_pair/pose.rs`, "A root at a found meeting"). A caller
excuses a shared vertex only where its meeting took in nothing.

## Owed

A meeting says how far it runs, and whether the two spans change sides inside
it. At a shared end that is the side by the joint against the side where the
spans first stand clear:

- the same: the cusp validates, as
  `a_tangent_cusp_on_near_concentric_carriers_validates_its_long_stretch` does;
- different: it is refused as a crossing;
- not decided: it says so, and that refuses.

`Parting` (PR 10332) may already hold the second half, its ends and sides. The
side at the joint is `judge_joints`' reading today, and there must not be two:
one asks the other.

**Closes when** a meeting says how far it runs, on which side of each other the
two are at its ends, and a leg that lies along the one before it for a while is
refused by its own pair.
