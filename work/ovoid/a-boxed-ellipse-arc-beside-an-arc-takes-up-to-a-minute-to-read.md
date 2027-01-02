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

- **Cause 1** (built, PR 11952): its own row's cure.
- **The bisections** (built): an end is brought to within a 64th of its way to the undecided middle,
  and no nearer. It stands where its side is proved, so the bracket holds every member's change
  as before. Only the subdivision's bisections do so. `curve_face/composite/walk.rs` bisects a side that
  the band decides, at `f64` too, where the stretch's edge is a place that is stored, and
  `pair_section/gap.rs` is left as it was.
- **The refused turn** (built): one walk, which reads past a refused piece clear of the arc and ends at
  the first that may be on it.
- **The circle's axes**: not built, as above.

252 readings of a joint over a box (six seeds of the test above), release, four runs at once, with cause 1
cured on both sides (PR 11952):

| | all readings | the slowest | verdicts, places, records |
|---|---|---|---|
| neither | 420 s | 33.9 s | |
| refused turn | 322 s | 32.2 s | identical |
| both | 251 s | 32.3 s | the numbers of 39 move, as below; no answer, refusal or reading changes its kind |

**Neither cure helps the slowest**, which is refused once a walk's pieces are spent
(`Unsettled::Exhausted`). The next goes from 16.5 s to 8.4 s.

**What moves under the bisections.** Each new bracket holds the old one and is at most 1.4% wider (742
brackets, each closed both ways and compared, before PR 11952). A crossing's root is the whole
bracket over a box, seldom either end being shown nearer zero (`placed_between`), and holds every
member's. A touch is its bracket's middle, and a place on the second curve is a foot found from the
first's: each is one place, which moves when a bracket does, and so does what is measured from it. Each
says how far a member's own can lie, which two readers leave out
(`a-found-meetings-ring-and-a-spans-ends-read-a-boxs-touch-as-one-place`).

Every decision of these readings was logged with the refused turn alone and with both, but for a
bisection's own: 706,155 of them, one for one. None changes its sign, and none goes from decided to undecided or back.
The distance between two meetings (`MeetRead::Same`) moves in 61 of them, by 4.7e-11 m at most, where it is 0.25 m.
The nearest that a moved one comes to an edge of the band is 6.5e-12 m, and there it moves by 1.4e-13 m.

**A conic against a face is read by the same bisection** (`curve_face/cross.rs`), and there answers do
change over a box. Its review drew 8,000 readings at each of three ε, conics against a sphere, a cylinder and a torus:

| ε | decisions differ | record or kind differs | answer differs |
|---|---|---|---|
| 1e-9 | 386 | 25 | 2 |
| 1e-6 | 191 | 44 | 5 |
| 1.37e-12 | 532 | 9 | 1 |

They go both ways, answered to refused and back, and none is wrong: every answer was asked at 12 of its
members, 124,872 in all. Three of them lose a meeting to a second window, where a number that stood within
1.2% of the band's edge is read from an end a little farther out: twice the residual at the root, once the
run from the root to the span's end. It saves about 30% of the time there.

**Where a walk would have run out past a refused piece**, it now gives that piece's reason and place
instead of `Unsettled::Exhausted`: some 14 of 12,000 ellipse pairs drawn at each ε.

Ten sketches with ellipse arcs, at `f64`, `Interval` and `Sym<Interval>`, stored and over a box, free
and guided, leave 84 records and 282 readings that are identical under either and under both.

**Its band.** P2 stands: what is left is paid by the joints under "Where" above.

**Done when** the circle's axes have a row of their own or a cure, and the reading of half a minute has its
cause.
