---
id: the-foots-gap-the-solid-rays-and-the-pair-walk-try-readings-in-turn-outside-the-reader-door
kind: issue
title: Foot::on_carrier, the point-in-solid rays and the Boolean's pair walk each try readings in turn outside the reader door, so their routes are on a leaf's record
status: parked
opened: 2026-12-05
priority: P1
cost: M
blocked_on: [an-undecided-unlogged-check-sets-a-ray-aside-and-leaves-nothing-on-the-leafs-log]
---


Decided on PR 7700 (Ev, 2026-12-05; `docs/ERROR-DESIGN.md` E6): a
reader that tries sufficient readings in turn owns its attempts,
records its answer once, and hands its caller nothing but that
answer; one door in `geom_core::k_stats` is where code may catch an
undecided reading and try another. The door and the side reader's
move through it are
`an-undecided-unlogged-check-sets-a-ray-aside-and-leaves-nothing-on-the-leafs-log`.
This row is the readers of the same kind that the designers named and
that unit leaves outside the door:

- `Foot::on_carrier`: a gap's escalation is left on the node where the
  clearance read after it answers the question.
- The point-in-solid rays (`solid_contain`), beside the side reader's.
- The Boolean's pair walk: pairs it examined and found apart are
  logged, so a box scalar's extra pruning candidates lengthen the
  record with no decision turned.

For each: what the question is, what the reader hands back (all of it
recorded, nothing else escaping), and a row that drives a document
over a box where the attempts differ from the witness's and the leaf
certifies. The census of catches outside the door stays at zero with
these inside it. A reader whose "answer" is more than a sign (a set
of pairs, a foot) records the whole of what it returns: that is the
condition E6's text is sound on.

One of the gates of `a-parted-leaf-panics-once-its-known-causes-are-closed`.
(BOXFINISH orchestrator)

## Measured (M20-pruning, 2026-12-05): the pair walk's route differs between `f64` members too, and there is a fourth reader

The probe lane, on `boxfinish/probe-switch-off` (test
`boxfinish_m19_probe::m20_pruning`), with the side reader's casts
already off the record (the "answer only" prototype) and the form
reading off; 64-leaf budget. Measured unless marked.

**The document** (through the public doors): the tilted cut (a unit
block less a slid prism over (−1, lift), (2, 0.9), (2, 3), (−1, 3)),
then a second subtract of a pocket, x in [0.4, 0.6], from below up to
a roof at y = `roof`. The slanted face's box reaches down to the roof
for `lift` below a threshold (−0.15 for roof 0.2, 0 for roof 0.3) and
not above it; the two faces are clear of each other by 0.13
throughout. Seven poses: 69 decided leaves part from the witness with
no decision turned; the control pose, whose box reaches no threshold,
certifies whole (60 leaves).

**What parts:**
- `plane_eq_parallel` verdicts present in one record and absent from
  the other at a Boolean node, the records then of different length:
  55 leaves (at the pocket's subtract, shorter by 151 or 209 or longer
  by 151 or 153; at the plain tilted cut's own subtract, shorter by 11
  or longer by 7). Inferred from the shape, not traced to the
  function: a face pair handed to the plane comparisons in one run and
  pruned in the other.
- `point_in_loop_side` where the leaf has `point_in_loop_arm`, the
  leaf longer by 2: 11 leaves. **A reader this row did not name.**
- `bool_point_in_solid_edge` where the leaf has
  `bool_point_in_solid_advance`: 3 leaves (the Boolean's own
  point-in-solid cast, named above).

**Fifty `f64` member rebuilds of each parted leaf, two kinds:**
- No member's record equals the witness's: 62 leaves (every
  `plane_eq_parallel` one). The `f64` members' own records part from
  the witness's, with no decision turned and (inferred: the faces are
  clear by 0.13) the same body. So the pair walk's route is not only a
  box-against-point difference: **which pairs are examined changes
  with the parameter at `f64`**, and the record holds it.
- Every member's record equals the witness's and only the box's
  differs: 7 leaves (6 `point_in_loop`, 1 point-in-solid). The leaf
  examines what no member examines.

**What this row takes from it.** The document is the row's driving
document for the pair walk and the loop reader ("a row that drives a
document over a box where the attempts differ from the witness's and
the leaf certifies"). `point_in_loop`'s arms join the readers above.
Not measured: which function prunes; whether the body is identical
across the first kind's threshold (it is inferred); the same poses on
main without the prototype. (BOXFINISH orchestrator)

## Registered by the reader door's census (2026-12-05)

The reader door's unit
(`an-undecided-unlogged-check-sets-a-ray-aside-and-leaves-nothing-on-the-leafs-log`)
pins every production catch of an undecided outcome outside the door
(`scripts/gates/reader-door-catches.sh`). These sites are registered
against this row, by file and function, in
`scripts/gates/reader-door-catches.counts`:

- The point-in-solid rays: `ray_walk::walk` (a `RayFault::InBand`
  read as a kept rung, and its `Answering::Any` ladder),
  `ray_walk::on_boundary` and `solid_contain::point_in_faces` (ladders).
  Under these rows `turned_inside`'s unlogged winding (F23) is caught
  outside the door: the next ray is read past it.
- The foot's gap: `curve_pair::span`'s held runs (`read`, `held_end`,
  `far_inside` twice, `clear_by`, `of`), each a `detached` run of
  `Foot::on_carrier` or the span's clearance, spliced superseded or not
  as the answer falls.
- `point_in_loop`'s arm (M20-pruning's fourth reader):
  `splitting::containment`'s held runs in `hit` and `read`.
- **Two the row did not name, found by the census** (unlogged doors
  whose undecided outcome is answered by another reading):
  `profile::seg::read_back_arc` (F24: a poisoned straightness reading
  falls through to the carrier's checks) and `topo::census::span_charge`
  (F25: a room not definitely positive reads the spans charged). Neither
  is measured to part a leaf; each is the door's shape.

**The crossing walk answers over its own in-band readings** (measured
by the reader door's unit, not seen by the census's shapes). A ray
that passes in band of an edge or a vertex records the escalation
(`side_at_infinity_edge`, `_edge_span`, `_vertex`, `_order` under the
aimed rows; the point-in-solid rows likewise) and is then read as
meeting the edge, half a crossing per face (`[verdicts]`); a ray across
a curved face does the same with its foot's polish
(`curve_foot_polish`) and its period's mark (`period_near_mark`).
Inside the side reader's door such a ray answers, and the escalations
it caught are recorded beside the answer (130 such answers over
editor-core's suite: `curve_foot_polish` 78, `period_near_mark` 32,
`side_at_infinity_edge` 10, `spline_face_line_winding` 5,
`curve_carrier_clear` 4, `spline_face_past_the_band` 1), so a leaf
holding one bisects as it did before the door. A first cut that took
none of those answers (the reader went on to the next ray) moved `f64`
results: a needle 21ε across no longer read its side, a revolved pocket
with a kink no longer finished, and a cavity with its spline walls
unreversed passed the at-rest gate, the volume reading its role where
the rays had read the walls' sense. On the tilted cut this is
the whole difference: with the answering ray's escalations dropped (the
M20 prototype) the cut certifies at ±0.025 and ±0.05 in 2 and 4 leaves;
kept, as the door keeps them, in 4 and 8, as before the door. A reading
in band of an edge wholly over the box is a definite "meets" by
`[verdicts]`, and only one that straddles the band's edge is undecided:
read that way at the walk, those leaves certify soundly. That repair is
the walk's, argued here.

**What the census cannot see, and this row holds**: the Boolean's pair
walk. Its route is taken on DECIDED comparisons of boxes (a pruning
query handing on candidates, `k_stats::mark_candidates`), no undecided
outcome is caught there, and M20-pruning measured that the route
differs between `f64` members too. The census's shapes name catches of
undecided outcomes; a route chosen by decided readings that differ with
the parameter is out of their reach and is this row's to argue.
(BOXFINISH reader-door lane)
