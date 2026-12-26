---
id: the-plane-reader-refuses-corners-and-pairs-that-seg-answers
kind: issue
title: The plane reader refuses corners and clear pairs that seg answers
status: dispatched
opened: 2026-12-26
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

P0, as what waits on it is: `profile-validation-reads-its-pairs-through-the-plane-instance` deletes `seg`'s
reader, and these profiles would stop validating with it.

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
root is now read from the shared corner too (`roots_from`, `pose.rs`). Of the 720 cases
of radius, place, angle and box at each ε, 81 lengths each, none refuses now at 1e-6 and
1e-9 and one at 1.37e-12 (a 10 m line at 5° to an arc of 100 m, 100 m off, at 2 ulp).
`a_boxed_corner_of_a_short_line_is_the_corner_alone` holds it.

**What is left of a found corner's root**, 3,000 corners drawn a tolerance, every
coordinate boxed, `seg` clear; left at `MeetRead::PairGap` before that change and after:

| box | 1e-6 | 1e-9 | 1.37e-12 |
|---|---|---|---|
| no width | 0, 0 of 1,860 | 5, 5 of 1,924 | 122, 101 of 1,818 |
| 2 ulp each side | 0, 0 of 1,859 | 7, 5 of 1,819 | 188, 156 of 1,641 |
| 1e-3 ε each side | 151, 83 of 1,695 | 231, 151 of 1,646 | 295, 225 of 1,596 |

No corner at an ordinary angle is among those left. Over these and boxes at the corner,
the centre or the far end alone, about 700 more are excused a tolerance and none is lost.
None of them crosses past 10 ε from its corner at any of 384 members tried. The same
reading for two circles won back about 0.1% of the draws, and was not kept.

At `f64` no root is left open: 1.7% to 3.4% of 40,000 refuse, at `CarrierRead::Gap`,
`MeetRead::Stretch` and `EdgePairPose::Centres`.

**No row holds the refusal for two ellipses, or an ellipse and a circle.** The old rule,
which dropped such a root unsaid, turns a row red when it is put back for a line and a
conic, or for two circles. Put back for these alone it turns none, and it barely differs
there. An ellipse for the leg in
`a_corner_off_its_arc_is_not_the_corner_alone_by_an_arc_with_a_boxed_centre` was tried,
and does not show it.

**First to try: the depth, and not the distance.** `seg` settles such a corner in
`end_in_stretch` (`crates/profile/src/seg.rs`), and its doc gives the proof (PR 11655).
Where the corner is within ε of both curves and nearer to a root than to every other,
the distance between the curves only falls from the corner to that root. So what lies
between is no deeper than the corner is off the curves, at every member, however far
along the root is: ε beside a line, and up to 2 ε between two arcs, since the corner may
stand ε off each, on either side. The reader could take an undecided root for the
corner's own by that, and it needs no angle.

It is another rule than this reader's today, by which a root more than 10 ε from the
corner is a place of its own at any depth. So it comes with a choice of which holds, and
with it change C5's sentence on what cannot be told from a meeting, the judge
`a_joint_that_the_instance_excuses_has_no_crossing_but_its_own`, and the rows of corners
off their arc in `in_one_plane_rows.rs`.

**Else the crossing angle.** The corner is within a known `h` of both curves. Where they
cross at an angle of `φ` or more all along the stretch about it, at every member, a root
stands within about `h/φ` of it. Where that is under the escalation, that root is the
corner's, and only the other is offered. It needs the bound derived with the curves'
bends. Neither way is built, or measured for how many it wins back.

**Lines and arcs do not move onto this reader before that is built, or measured to be not
worth it.**

## Owed

A carrier reading left in the band is read again from the two segments, as `seg` does,
before the pair refuses; and one of the two ways above, or the measurement against both.

**Closes when** the reader answers the clear pairs, and each corner that it still refuses
is one that ought to be, by a judge that is neither reader.
