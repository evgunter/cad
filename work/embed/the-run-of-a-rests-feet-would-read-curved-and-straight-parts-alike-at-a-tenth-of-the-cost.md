---
id: the-run-of-a-rests-feet-would-read-curved-and-straight-parts-alike-at-a-tenth-of-the-cost
kind: issue
title: A rest beside a curved carrier is placed in pieces shorter than its trim distance, so it costs seconds; the run of its feet, placed as one connected set, reads it in tens of pieces
status: open
opened: 2026-12-23
priority: P1
cost: M
---


Tried in scratch by the trace of the curved rests (2026-12-23). The
prototype is on `embed/rest-feet-run-prototype` (`by_feet` in
`crates/topo/src/clearance/part_distance.rs`; not for merge). To be its own
unit, after the rest ask is wired (EMBED orchestrator, 2026-12-23).

**The cost today.** `by_placement` cuts a rest into pieces shorter than its
distance to the trim, which beside the head is one band and ε. An edge that
runs along the other face's carrier is cut so all along. On
`a_curved_pair_parting_beside_a_shared_arc`'s body, a hundred units out:

| rests | today | the run of the feet |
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

**The reading.** Cut the rest in order. A piece's feet are the carrier
points within its own distance of it (`cell_region::Near`), or the box of
the feet where that set is too thick. Clear them from every stop of the trim
past its error, by step 1 of `near_region_lifted` alone. Consecutive pieces
share an end and so a foot, so a run of cleared pieces is one connected set
of the carrier off the trim, and one station places it all. Placed off the
face, every nearest point of the face is on its trim, and the rest stands
its trim distance off. A piece's length is then about its feet's distance
from the trim, so a rest takes tens of pieces.

**What it would replace:** `by_projection` and `by_placement` both.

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
from the face's window, and by its feet where the boxes overlap: 17 asks of
the face's door for the cylinder's, 35 and 47 for the torus's.

**Mutants.** Red: a run that hands its side on past a piece that stands
clear; an unplaced run read as clear; stops dropped, or arcs alone; a set read at no
reach; a stop with no error of its own read at none; a set of two pieces of
the carrier taken for one (a line between a cone's two nappes then clears at
0.79 of a band from the face). Two guards of the argument no row
distinguishes: that the carrier is cut in one piece at the band as well as
at the set's reach, and that a cone's box of feet is read only on its nearer
line. On every fixture tried another guard refuses the same part.
