---
id: the-run-of-a-rests-feet-would-read-curved-and-straight-parts-alike-at-a-tenth-of-the-cost
kind: issue
title: A rest beside a curved carrier is placed in pieces shorter than its trim distance, so it costs seconds; the run of its feet, placed as one connected set, reads it in tens of pieces
status: closed
opened: 2026-12-23
closed: 2026-12-23
branch: embed/rest-feet-run
priority: P1
cost: M
---


**Closed: built on `embed/rest-feet-run` (PR 10051), as "Built" below says.**
Down to there is the finding as it was made, before the reading existed:
"then" is `by_projection` and `by_placement`, the two readings it
replaced, and the figures are a prototype's
(`embed/rest-feet-run-prototype`, a trace of the curved rests, 2026-12-23).

**The cost then.** `by_placement` cuts a rest into pieces shorter than its
distance to the trim, which beside the head is one band and ε. An edge that
runs along the other face's carrier is cut so all along. On
`a_curved_pair_parting_beside_a_shared_arc`'s body, a hundred units out:

| rests | then | the run of the feet |
|---|---|---|
| 8, a circle against a cylinder | 17.0 s | 1.6 s |
| 16, an ellipse against a cylinder | 9.2 s | 3.6 s |

**Not only cost: a valid body refuses without it** (2026-12-23, with the
rest ask, the edge's head, the near run's chord and the moved trim's bound
in one scratch tree). `sweep::all`'s
`a_lens_cell_wide_past_its_ball::a_lens_cell_wide_past_its_ball_is_embedded_in_every_pose_at_f64`
refuses `RunCuts` as built: an ellipse edge about a metre long lies on the
other face's cylinder all along and is parted from it only through its
trim. `by_placement` spends its 65 536 pieces on the first 4e-4 of the
parameter, and the cells spend theirs beside the vertex. With the prototype
on that tree the row passes in every pose, each rest in at most 71 pieces.

An ellipse edge against a cone face
(`a_cone_apex_meets_a_vertex::the_body_two_tipped_cones_share_is_refused_within_a_few_splits`,
`10v3` against `1v3`) also refuses `RunCuts`. The prototype clears its feet
of the trim and cannot place their station: the point door reads a chart
with a singular point at the band.

**The reading proposed.** Cut the rest in order. A piece's feet are the carrier
points within its own distance of it (`cell_region::Near`), or the box of
the feet where that set is too thick. Clear them from every stop of the trim
past its error, by step 1 of `near_region_lifted` alone. Consecutive pieces
share an end and so a foot, so a run of cleared pieces is one connected set
of the carrier off the trim, and one station places it all. Placed off the
face, every nearest point of the face is on its trim, and the rest stands
its trim distance off. A piece's length is then about its feet's distance
from the trim, so a rest takes tens of pieces.

## Built (2026-12-23, `embed/rest-feet-run`)

`part_distance::by_feet` (`crates/topo/src/clearance/part_distance.rs`)
replaces `by_projection` and `by_placement`, for points, parts and rests.

**Why a foot off the face clears.** The carrier points within the band of a
point of the part are one connected set (`cell_region::cuts_in_one_piece`,
which gives a cone a reach local to the piece). The trim is past the band
from the point, so none of them is on it, and they lie on one side of it
together with the point's nearest carrier point, its foot. The first design
went by the line to the nearest face point being square to the carrier; that
needs one foot and a smooth carrier, and this needs neither.

**Why one station places a run.** Each piece's feet lie in a connected set
that misses every stop past its error (`cell_region::near_is_free`, whose
stop-clearing step is `cell_region::clears_every_stop`). Consecutive pieces
share an end, whose foot is in both sets.

**What it decides, against the two it replaces** (both asked side by side of
every part, `f64` and `Interval`):

| bodies | asks | decided by the old and not the new | by the new and not the old |
|---|---|---|---|
| topo's rest, near-run, notch, tongue, stratum and vertex-alone rows | 51 472 | 0 | 185 |
| sweep's `ci` rows | 314 | 0 | 0 |

No ask was decided two ways. On topo's rows the readings take 10.8 s in all
against 23.7 s.

**Rows** (`part_distance/feet_rows.rs`): each a clear beside a near miss,
with its distance in closed form, at rest and moved. They cover parts that
come down over the face, a slot and a tongue, laps of a closed carrier, a
cone and a sphere's pole, a trim with no error of its own, and a circle on
the face's own cylinder or ring torus far from the face.

**A circle on the face's own carrier.** A rocker's rim on its plate's
cylinder took 65 537 pieces before, for its distance to the carrier is
nothing all along. It clears at once where the part's box is past the band
from the face's window, and by its feet where the boxes overlap: as one
piece on the cylinder, whose axis it shares, and in tens on the torus.

**The fix pass** (2026-12-23, after two reviews). Beside a curved trim the
reading cost more than the two it replaced, and where it handed a part on it
had first spent every piece it had. Four causes, each mended:
- **A piece's reach was read by the mean value**, past its true distance by
  about the square of its length, however closely it followed the carrier. A
  circle's signed distances are now read by its own angle too
  (`geom::cover::arc_forms`), so one that shares the carrier's axis is one
  piece at every gap.
- **Every piece read every stop**, where most clear by the part's own
  distance to the trim. The part is read by that alone first
  (`StopsBy::PartDistance`), and by the stops (`StopsBy::NearRuns`) where it
  does not decide.
- **A point that does not clear alone** ends the reading: no piece about it
  ever clears.
- **What is left is looked at** after 16 pieces and each time they double
  (`will_fit`), and the part is handed on where it will not fit.

One part's whole reading at opt level 1, the body moved (`before` the head
that was reviewed, `main` its two readings):

| part | before | now | main |
|---|---|---|---|
| a circle over the drum's rim, 1e-3 off | 0.54 s | 4 ms | 0.26 s |
| the same, 1e-4 to 2e-8 off | 1.6 to 2.5 s, undecided | 4 ms, clear | 1.4 to 2.3 s, undecided |
| a circle about a 160-gon in its plane, 1e-4 off | 6.8 s | 26 ms | 5.7 s, undecided |
| the same, 1e-6 off | 15.2 s, undecided | 27 ms, clear | 5.8 s, undecided |
| an arc 0.95 of a band inside the drum's wall and over its rim, 1.34 bands off, undecided | 2.0 to 2.4 s | 0.50 to 0.65 s | 0.43 to 0.45 s |

On topo's rest, near-run, notch, tongue, stratum and vertex-alone rows (all
but two long ones) every one of 51 970 asks is decided: all 51 792 that
`by_projection` and `by_placement` decide, the same way, and the 178 they do
not. That takes 8.7 s against 76 s.

No verdict was wrong on 13 548 random parts whose trim is past the band,
against their distances in closed form. Eight of those `by_projection` or
`by_placement` decide and this hands on, two lines beside a torus and six
that meet a face within the band; the cells then decide each the same way.
The head that was reviewed handed on 16 of 5 376.

On random parts beside thirteen faces (1 396 in the last run) it takes 20 s
against 81 s. **About one in ten takes over twice main's time**, each at most
0.3 s: a cubic that crosses the face within the band, which main refuses at
its first piece placed and this at the piece that reaches there, or one that
clears in a few of main's pieces. Of the parts over half a second, one (a
cubic beside a cone, undecided by both) took 1.6 to 2.0 times main's over
three runs, and no other over 1.5.

**Mutants** (after the fix pass below). Red: a run that hands its side on
past a piece that stands clear; an unplaced run read as clear; the edges of
the trim dropped, or its last one alone; the trim's distance read from above;
the part's own distance to the trim taken for one of its projection or its
feet; a stop with no error of its own read at none; the box of the feet not
read; a circle's signed forms read narrower than they are; the look ahead left
out. A set read at half its reach, or at none, is red in `cell_region`'s own
row. No row tells three guards, and each is kept:
- **a vertex's stop left out**: a set crosses the trim over an edge, whose
  stop holds its ends. The vertex is read for its error, which may be the
  greater;
- **the station's distance left out of the set's reach**: the station is the
  middle's own foot, so it stands no farther than the piece's greatest
  distance but for rounding, and what it guards is that rounding;
- **the carrier shown cut in one piece at the band as well as at the set's
  reach, and a cone's box of feet read only on its nearer line**: on every
  fixture tried another guard refuses the same part.

A steep stretch is no longer cut before its stops are read (`STEEP`, which no
row told): the first of the two readings below does what it was for.

**What the rests take, with their ask wired in a scratch tree** (pieces cut,
and stations placed, a rest or a part; nothing below is on main until the
ask is wired):

| bodies | rests and parts | cleared, median / most pieces | most stations |
|---|---|---|---|
| the tour's stops up to the teapot | 1 751 | 1 to 117 by carrier / 117 | 2 |
| the lens cell, every pose | 136 | 60 (mean) / 103 | 1 |
| the curved pair, every pose, `f64` | 98 | 59 (mean) / 103 | 1 |
| the pierced ring, every pose | 191 | 8 (mean) / 135 | 2 |
| the fat ring's narrow notch, every pose | 247 | 9 (mean) / 167 | 2 |

The lens cell, the curved pair, the pierced ring, the narrow notch and the
one-face torus cut are then embedded in every pose their rows ask. The
rocker's tour stop takes 8.1 s against 81.4 s.

**What it still hands on.**
- A part whose feet clear every stop and whose station the face's door
  leaves unplaced: the tie bars' `T ∖ P` (a line beside a torus, 55
  pieces) and the tipped cones (`RunCuts` both). A point beside a torus in
  the wide bar, the coaxial seam and the vertex on the box face is handed on
  the same way, and those bodies stop earlier, at a head's floor.
- A face on a spline carrier, which has no closed form: at once, uncut.
- A spline edge over a plane face, where no piece clears at the cutter's
  floor (127 pieces at most on the tour, 192 on the elbows).

**Review tier: dual, letter H** (EMBED orchestrator, 2026-12-23, before any
draw).
