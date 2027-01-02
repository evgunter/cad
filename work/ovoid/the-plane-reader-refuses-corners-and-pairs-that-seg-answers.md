---
id: the-plane-reader-refuses-corners-and-pairs-that-seg-answers
kind: issue
title: The plane reader refuses corners and clear pairs that seg answers
status: closed
opened: 2026-12-26
closed: 2026-12-27
priority: P0
cost: H
branch: ovoid/reader-answers-corners
---

Found by the seg differential (`crates/profile/tests/common/plane_differential.rs`,
`Difference::InstanceRefuses`), `seg` being `profile::seg`'s pair reader. The reach
fuzz, seed 1, ε 1e-9, `f64`. The predicate is the one that the reader left in its band.

| source | pairs | the reader refuses, `seg` answers | of those, `seg` finds nothing | `seg` finds one contact |
|---|---|---|---|---|
| `draw` | 37,673 | 2,787 | 140 | 1,123 |
| `rivals` | 29,366 | 720 | 1 | 382 |
| `joint` | 19,096 | 4,368 | 0 | 1,724 |

- **"Nothing" is a clear pair**: a profile of it validates today and would refuse. 133 of
  the 141 are left at `geom::CarrierRead::Gap` or `Clear`: the whole carriers are in the
  band of each other, and the segments may be nowhere near there.
- **At `joint` the one contact is the shared corner**, which the pair pass excuses. So 9%
  of the corners drawn there would refuse. 1,310 are left at `geom::CarrierRead::Gap`,
  413 at `geom_brep::MeetRead::Stretch` and 1 at `PairGap`.
- Where `seg` finds more, the profile refuses either way, for a different reason.

The draws are made to be near the band, so the shares are no measure of real sketches.
Whether each corner is sound was not judged: some are slivers
([`a-meeting-does-not-say-how-far-its-stretch-runs`](a-meeting-does-not-say-how-far-its-stretch-runs.md)).

## Over a box, a sound corner near a tangent refuses

A root whose distance from a found corner is not decided over a box is held as undecided,
and the pair refuses (`crates/geom-brep/src/curve_pair/pose.rs`, "A root at a found
meeting"). The computed root is as wide as its rounding over the crossing angle, far wider
than the true one. Corners that `seg` clears at `Interval`, that the reader excused at
4f54eab5d0 (by dropping such a root unsaid) and refuses now, 16,000 drawn a tolerance, a
quarter of them ordinary corners at any angle:

| box | 1e-6 | 1e-9 | 1.37e-12 |
|---|---|---|---|
| no width | 0 of 9,903 | 17 of 10,296 | 592 of 9,766 |
| 2 ulp each side | 0 of 9,883 | 34 of 9,817 | 923 of 8,878 |
| 1e-3 ε each side | 510 of 8,996 | 963 of 8,870 | 1,281 of 8,647 |

- None is an ordinary corner, and all of those had legs of about a metre. All but two are
  legs near a tangent, or on a corner drawn up to 0.95 ε off its arc.
- Of the 923, `f64` excuses 763.
- No smooth joint of a line and an arc, of two arcs, or of an arc and an ellipse, and no
  corner of a half ellipse closed by its axis (1.5:1 and 10:1, either axis) is among
  them, over 2,000 of each kind, at no width and at 2 ulp.
- These rows expect the refusal: `an_end_of_each_that_is_one_vertex_is_a_meeting_unread`,
  a chord and an arc known to 1e4 zeros, and
  `a_two_leg_loop_that_crosses_beside_each_vertex_is_not_its_vertices_alone`
  (`in_one_plane_rows.rs`). At 1.37e-12
  `a_joint_at_a_crossing_of_near_concentric_carriers_is_a_corner`
  (`crates/profile/tests/rejections.rs`), a corner that `seg` validates, lists it.

- **With a wider box an ordinary corner refuses too.** Half of the 2:1 ellipse from (2, 0)
  to (−2, `y`), and the line from there to (0, −3), which leaves it at about 34°, with `y`
  in a box of ±0.3 ε: clear. At ±0.6 ε and wider: undecided, at 1e-6, 1e-9 and 1.37e-12
  alike (`a_boxed_vertex_is_excused_by_its_name`, `crates/profile/src/seg.rs`). The reader
  excused it at 4f54eab5d0 at ±5 ε. A stored ellipse arc's landing check stops such a box
  before any pair is read, so only a constructed corner gets this far.

**An ordinary corner of an arc and a short line refused too, and no longer does.** The
line's direction is known to about `w/L`, `w` the half-width of the box and `L` its
length, and its carrier took that across the arc's radius `r`: a line shorter than about
`10·r·w/ε` refused at 45°, and one shorter than about `60·r·w/ε` at 5°. At 1e-9, 2 ulp
and `r` = 1 m that was 3 µm at the origin and 0.4 mm at 100 m off; at 1e-3 ε, 1 cm. The
two spans part at the corner by a line through it, which is asked of a refused pair (the
next section). `a_boxed_corner_of_a_short_line_is_the_corner_alone` holds it.

**What is left of a found corner's root**, 3,000 corners drawn a tolerance, every
coordinate boxed, `seg` clear; left at `MeetRead::PairGap`:

| box | 1e-6 | 1e-9 | 1.37e-12 |
|---|---|---|---|
| no width | 0 of 1,860 | 5 of 1,924 | 122 of 1,818 |
| 2 ulp each side | 0 of 1,859 | 7 of 1,819 | 188 of 1,641 |
| 1e-3 ε each side | 151 of 1,695 | 231 of 1,646 | 295 of 1,596 |

These are before the two spans were read, which parts every corner at an ordinary angle
that the row above draws.
**Reading a line's root from the corner too was tried, and taken out**: with the spans
read it wins back 9 corners of 5,000 at 1e-6 and 7 at 1.37e-12, no row of the workspace
could tell it from its absence, and it is a second way to one answer.

At `f64` no root is left open. What refuses there is the next section's.

**No row holds the refusal for two ellipses, or an ellipse and a circle.** The old rule,
which dropped such a root unsaid, turns a row red when it is put back for a line and a
conic, or for two circles. Put back for these alone it turns none, and it barely differs
there. An ellipse for the leg in
`a_corner_off_its_arc_is_not_the_corner_alone_by_an_arc_with_a_boxed_centre` was tried,
and does not show it.

The depth of the lobe beside a corner would win back most of what is left. It changes C5,
so it has a row of its own:
[`a-boxed-corners-own-root-could-be-excused-by-the-depth-of-its-lobe`](a-boxed-corners-own-root-could-be-excused-by-the-depth-of-its-lobe.md).
**Profile's pass has made that choice for a root that the reader names**: a crossing that
closes a lobe within the zero is the corner's own (`crates/profile/src/meeting.rs`,
`read`). What is left is the root that a box leaves undecided.

## Two carriers in the band of each other, where the segments are not

**A refusal is read again from the two spans** (`InOnePlane::meet`,
`crates/geom-brep/src/curve_pair/plane.rs`), by the census's own reading of whether two
spans stand apart (`parted_past_ends`, `beside.rs`). It is asked only where the refusal
found no meeting but the shared vertices, and it says "apart past those" or nothing. So no
answer moves. It parts two legs at their corner by a line through it, and allows no pass
over the other leg there, however shallow, so C5 is as it was.

**Most refused corners ought to be refused.** Where a leg's far end is within the
escalation, 10 ε, of the other leg, the segment after it starts there, and has no vertex of
that other leg to share. So the pair of those two is in the band, and the loop refuses by
it. **But a loop of three can hold such a corner**: its third segment ends at the other
leg's far end, so it shares a vertex with each. A few of those validate by `seg` and are
refused here; the switch's row counts them
([`profile-validation-reads-its-pairs-through-the-plane-instance`](profile-validation-reads-its-pairs-through-the-plane-instance.md),
"Pairs that would stop validating"). Of 40,000 drawn a tolerance, `f64`, seed 1, those that `seg` clears
and the reader refuses, before the spans were read and after:

| the two legs | 1e-6 | 1e-9 | 1.37e-12 |
|---|---|---|---|
| never leave the band of each other | 672, 672 | 714, 714 | 397, 397 |
| leave it, and come back into it | 64, 64 | 130, 130 | 1, 1 |
| **leave it for good** | **51, 9** | **1, 0** | **1, 0** |
| of `seg`'s clear | 24,835 | 25,819 | 24,663 |

- **None of the first two rows is answered now**, and all that is newly answered is of the
  third: `what_the_spans_answer_parts_for_good` (`in_one_plane_rows.rs`) judges that of
  each.
- **The nine left are at the band's edge**: past the corner their legs come to 10.0001 ε to
  10.0013 ε of each other. All are at `EdgePairPose::Centres`, two arcs that run on through
  the corner on nearly one circle.
- By cause at 1e-6, after: `CarrierRead::Gap` 440, `EdgePairPose::Centres` 110,
  `MeetRead::Stretch` 195.
- So the share that this row opened with, 9% of the corners drawn, was the draws': they are
  made to be near the band.
- Another 157 at 1e-6 that `seg` itself leaves undecided are answered, and all of them part
  for good.

**One kind that parts is still refused**: a fold whose legs leave along one tangent and
lean apart by less than they bend. No line stands between them. Three turned up in some
150,000 corners at 1e-6, their far ends 10.1 ε to 14.3 ε off, and
`a_corner_that_is_refused_has_a_far_end_in_the_band` (`plane_differential.rs`) sets it
apart by name.

**Pairs that share no vertex.** Those that `seg` clears, 40,000 a source, seed 1:

| | 1e-6 | 1e-9 | 1.37e-12 |
|---|---|---|---|
| `f64`: now answered, still refused | 195, 28 | 130, 11 | 112, 4 |
| `Interval`, no width: still refused, of 6,000 | 3 | 3 | 2 |
| `Interval`, 1e-3 ε each side: still refused, of 6,000 | 10 | 18 | 10 |

- **What is left at `f64` stands 10.0000 ε to 10.0004 ε apart**, a hair past the edge.
  The differential holds every such pair past 1.1 of the escalation to an answer.
- Over a box most are within 10.01 ε. A few are long arcs almost parallel to each other,
  up to 5e4 ε apart, that take more readings than the cap allows
  (`EdgePairPose::TouchSpread`).
- Of 386,653 pairs at the three tolerances, none that was answered before is answered
  otherwise, at `f64` or `Interval`.

**Corners over a box.** 3,000 drawn, over the boxes of the first table and at the corner,
the centre or the far end alone: up to 79 more are answered a kind of box and tolerance,
and every one of them parts for good. What is left that parts is at
`MeetRead::PairGap`, the corner's own root above.

**What it costs.** Only a refused pair pays. An end that is certainly in the band settles
it with one reading. Else the spans' nets are read, at most 4,096 pairs of pieces a time
(`PARTED_VISITS`), and past that the first refusal stands. In an optimised build 99 in 100
pairs of the draws are read whole within 1 ms at 1e-6 and 5 ms at 1.37e-12, and the worst
of 250,000 took 33 ms.

**The census shares the reading of a corner** (`apart_past_ends`), which asks since here
that two legs have run past what their starts are off by. Where a plane is given it falls
to its walk. Where none is, the walk has no side to read, and the pair is not shown apart:
of 14,693 drawn corners at 1e-6 with no plane, 60 went so. A review judged 58 like them: 26
do cross, and 32 part for good. In `topo` only `edges_apart` can give no plane, for two edges
on a curved face. The suites' bodies give a dozen such pairs with a shared end, and none of
them moved.

Over a box the carriers say how far their ends are off only to the box's width, so a wide box
lost corners too: 37 readings, all in one drawn row of `topo`'s slow set. Those are read
again. An edge's certificate puts its end within the zero of the vertex at every member, so
the census takes two zeros there at the most. The plane's reader had no such certificate then,
and read the box's width; a segment's own checks tell it since (`Span::own_within`).

## Closed (2026-12-27)

The reader answers the clear pairs, and each corner at `f64` that it still refuses has a
leg that ends in the band of the other, but for those at the band's edge and the fold
above. Not every loop with such a corner is a sliver, and what the switch would lose by it
is in the switch's row. Over a box what is left is
[`a-boxed-corners-own-root-could-be-excused-by-the-depth-of-its-lobe`](a-boxed-corners-own-root-could-be-excused-by-the-depth-of-its-lobe.md).
