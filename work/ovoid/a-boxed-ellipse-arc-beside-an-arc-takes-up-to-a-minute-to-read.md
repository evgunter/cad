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
beside either takes a tenth of a second on average, and some take as long: a line of some
tens of ε beside an ellipse arc of half a metre, a semi-axis known to a millimetre or a
tenth, took 25 to 196 s in six of a review's first 76 draws, before this reader and after.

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
read past it. Half of that second walk's pieces (6,516 of 12,155) were read by the first, and the
session remembers their forms, so the repeat itself is cheap: 4% of the joints' time. What costs is
the rest of the turn, which is read to its end though a refused piece on the arc has settled the
answer.

**Why one walk reads up to 1,900 pieces.** The 26 walks of more than 100 pieces hold 17,584 of the
18,980 traced. In the five largest, one conic is of metres and the other a circle of 1e-7 to 1e-6 m whose size is
known to a quarter of itself. The circle's own axes run from its centre to its start, so their
direction is known to half a radian or so, and `level_at` reads a place by its parts along them. An
offset of metres that is known to 1e-7 is then uncertain by metres along each axis, and the level
`F` by a factor of 20 to 25, where the radius alone would leave 2.8. So a piece clears the circle only once it is
some twenty times narrower than its distance asks, at each of some 23 doublings from the
circle's size to a metre: some 40 pieces at each.

A circle's level does not turn on its axes. Read as `|w|²/r² − 1`, the pieces fall from 37,611 to 8,798
over the 180 joints below. **It does not pay as tried**: each reading costs so much more that the joints
go from 150 s to 185 s, and one of them answers where it refused. The form of that reading is what a
cure would have to find.

## What cures it

- **Cause 1**: its own row's cure.
- **The bisections** (built): an end is brought to within a 64th of its way to the undecided middle,
  and no nearer. It stands where its side is proved, so the bracket holds every member's change
  as before. Only the subdivision's bisections do so. `curve_face/composite/walk.rs` bisects a side that
  the band decides, at `f64` too, where the stretch's edge is a place that is stored, and
  `pair_section/gap.rs` is left as it was.
- **The refused turn** (built): one walk, which reads past a refused piece clear of the arc and ends at
  the first that may be on it.
- **The circle's axes**: not built, as above.

180 joints (six seeds), release, cause 1 not cured, four runs at once:

| | all joints | the slowest | verdicts, places, records |
|---|---|---|---|
| today | 297 s | 11.7 s | |
| bisections | 227 s | 11.2 s | 28 joints' numbers move, as below; no answer, refusal or reading changes its kind |
| refused turn | 233 s | 8.9 s | identical, byte for byte |
| both | 185 s | 6.9 s | as the bisections' |

**What moves under the bisections.** Each new bracket holds the old one and is at most 1.4% wider (the
742 brackets of these joints, each closed both ways and compared). The numbers read from them:

- The largest move is 1.8e-4 m. It is one end of a refusal's margin (`EdgePairPose::CoplanarSubSide`)
  that straddles zero by far more than the band either way. Most moved enclosures hold the old one and
  are at most 1% wider.
- Four do not hold the old one: a root's parameter, by 6.4e-13, and three distances between two
  meetings (`MeetRead::Same`), by up to 2.1e-13 m. A root is reported as the end of its bracket whose
  residual is nearer zero (`placed_between`), and a touch as its bracket's middle. Each is one place in
  the bracket and no enclosure of every member's root, before as now, so another bracket gives another
  place.
- `MeetRead::Same` is decided against the band's far edge, so a decision does read a moved number, here
  moved by 2e-4 of ε. In these joints no moved end changes its side of ±ε or of the escalation width.

Ten sketches with ellipse arcs, at `f64`, `Interval` and `Sym<Interval>`, stored and over a box, free
and guided, leave 84 records and 282 readings that are identical under either and under both.

**Its band.** P2 stands: what is left is paid by the joints under "Where" above, and a sketch pays
cause 1, whose row is P1.

**Done when** both are in, with the rows that count their readings, and the circle's axes have a row
of their own or a cure.
