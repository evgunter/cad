---
id: a-boxed-ellipse-arc-beside-an-arc-takes-up-to-a-minute-to-read
kind: issue
title: An ellipse arc beside another arc, over a narrow box, takes up to a minute to read
status: open
opened: 2026-12-27
priority: P2
cost: M
---

One read of a pair (`crates/profile/src/meeting.rs`, `read`) at `Sym<Interval>`, of an
ellipse arc and another arc that share a vertex, takes up to two minutes in a test build. A line
beside either takes a tenth of a second on average.

- **Where**: boxes of a few ε, and arcs whose size is some tens to thousands of ε with a
  box a quarter as wide. Of 356 such joints drawn, seven took more than 10 s. At boxes of
  a millimetre and more on arcs of a metre they take some 3 ms.
- **It is not a corner's cost**: the slow reads end in a refusal or in an answer alike, and they take
  as long before the reader was told of a segment's own ends (58 s and 52 s on one draw).
- **Two half ellipses that make a loop**, one of them with a semi-axis known to a millimetre,
  take 10 s a validation. An outline of that kind is a sketch.

`a_joint_of_an_ellipse_arc_and_an_arc_cleared_over_a_box_crosses_nowhere_else`
(`crates/profile/src/boxed_joint_fuzz.rs`) draws them.

## Two causes, measured 2026-12-27

Both are one fault: over a box, a search asks the symbolic tier again and again for a sign at a
fineness that the box cannot show, and each ask climbs the ladder to no answer. Release build, one
symbolic session a joint.

**1. A foot's bracket** (`proved`, `crates/geom/src/curves/one_foot.rs`). It is
`a-moving-foots-bracket-is-found-by-trying-every-width-from-one-unit-up` (SCALAR, P1), which has the
cause and a cure. It is nearly all of what a sketch pays here. In a slot whose ends are half
ellipses, 1.4 m by 0.6 m, each size known to a millimetre and the whole turned by 0.4 rad, a pair is
in it for 88 to 93% of its instructions. A line and a half ellipse that share a corner take 96 tries
of 8 ms, and two of them prove a bracket.

It is the memory too. Each try leaves the forms of its own two places in the session, which holds
them until it ends. With the tries bisected instead of walked, one pass over the pairs of that slot
that `validate` reads, its four corners and its two sides (the two half ellipses are passed over by
their boxes), each in a process of its own:

| | today | bisected |
|---|---|---|
| turned | 4.2 s, 0.54 GB | 1.0 s, 0.14 GB |
| along the axes | 0.8 s, 0.09 GB | 0.2 s, 0.02 GB |

**2. A sign change's bracket** (`sign_change`, `crates/geom-brep/src/piece.rs`). It is what the
drawn joints pay most for. Where a middle has no proved side, each end is moved towards it until it
is a neighbouring float: by the code, some fifty halvings a side, most of them where the box
decides nothing. One root placed so takes up to 4 s. Of 165 s in the subdivision's walks (`half_angle.rs`, the
walks of 0.2 s and more, four seeds of the test above, with cause 1 cured):

| | s |
|---|---|
| bisections: a root placed (67), a touch's turn (22), a touch's clear ends (10) | 99 |
| pieces read, 27,565 of them: clear (44), monotone (11), convex (3) | 58 |

Cut the other way, 60 s of the 165 are a second walk of the same turn:
`certified_subdivision_touching` walks until a piece refuses, and then walks again from the start to
read past it.

## What would cure it

- **Cause 1**: its own row's cure.
- **Cause 2**: stop moving an end once it is within a share of the bracket of the undecided middle.
  Each end still stands where its side is proved, so the bracket holds every member's change
  as it does now, and is wider by that share at most.
- **The second walk**: keep what the first walk settled, and go on past the refused piece from there.
  What each walk leaves on the record has to be looked at first. Not tried.
- **The pieces**: a walk that reads past a refusal reads up to 1,900. Why so many are neither clear
  nor monotone is not known.

**Tried and not kept**, on 180 joints (six seeds), with a share of 1/64:

| | all joints | the slowest |
|---|---|---|
| today | 296 s | 12.7 s |
| cause 1 cured | 222 s | 11.8 s |
| causes 1 and 2 cured | 149 s | 10.9 s |

Every joint ended in the same kind of answer or refusal in all three. Places, bounds and records were
not compared, and no other suite was run. `sign_change` also serves `curve_face/spiric_plane.rs` and
`pair_section/gap.rs`, whose answers a wider bracket can move.

**Its band.** P2 stands, for cause 2 and the second walk: they are paid by the joints
under "Where" above, and the slot hardly pays them. What a sketch pays is cause 1, whose row
is P1.

**Done when** an end is moved no further than its bracket asks, a refused turn is not walked from
the start again, and a row counts the readings.
