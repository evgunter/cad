---
id: tier3-never-checks-a-planar-loop-is-simple
kind: issue
title: tier 3 never checks a planar loop is simple - a section face whose loop runs through its own vertex passes every tier
status: closed
opened: 2026-10-01
closed: 2026-12-24
priority: P1
cost: M
branch: restfront/loop-crossing
pr: 9830
---


Found by the REACH plane × cone split fix pass (PR #3688, 2026-10-01).

## What happens

`topo::validate_geometric` checks a planar face's loop winding sign
(check 6) and its rings' nesting (check 9), but never that the loop is
SIMPLE — that its edges meet only at the vertices they share. A loop
that passes through itself bounds a region of winding 2 somewhere, and
every other tier-3 check reads it as an ordinary face.

## Evidence

Before the split's apex-window fix, the upright cone (`revolve` of the
triangle `(0,0), (1,0), (0,1)` about `y`) cut through `(0, 0.4, 0)` with
normal `(sin 0.5, cos 0.5, 0)` gave a lower half of volume 1.0815, more
than the whole cone (`π/3`), which passed tiers 1, 2 and 3. Its planar
section face carried two edges on one ellipse with parameters
`(π, 7.539)` and `(1.256, π)` — together the whole ellipse — plus a line
chord: the loop ran through its own vertex `(0.732, 0, 0.681)` in the
middle of the first ellipse edge. The split defect is fixed
(`chord_join::run_azimuth_window`); this check would have caught it.

## Acceptance

- Tier 3 refuses, with a typed `ValidationError` naming the face and
  the two edges, a planar face whose loop has two edges meeting
  anywhere but a shared end vertex (edge interior against edge or
  vertex), on line, circle and ellipse carriers; an in-band contact
  escalates.
- A row builds the self-touching section face above (or the same loop
  by hand) and sees the refusal; the shipped corpus stays green.
- Spline and spiric loop edges are named as the check's residue.

Related: the curved-surface half of the same statement is
`validate-tier3-curved-boundary-containment`.

## Design question (2026-12-19, lane `restfront/planar-loop-simple`, PR 9602)

PR 9602 built the arm as the acceptance above words it
(`crates/topo/src/loop_simple.rs`). It refuses
`ValidationError::LoopMeetsItself` wherever two edges of one loop of a
planar face meet other than at an end they share (by point key). A
contact in band refuses `LoopSelfContactUndecided`. Hosted CI showed
that the acceptance contradicts ratified README text: a loop meeting
itself at a point is a legal at-rest form when a contact record backs
it.

- `crates/topo/README.md`, C-clauses ("A contact record is a pair of
  cells, one from each touching shell (or two of one shell, where a
  piece touches itself; vertex, edge or face) … A vertex resting on an
  edge's interior is the record (vertex, edge)"). The output stage's
  join turns a v-v record into that (vertex, edge) record when it joins
  a vertex away.
- "Vertex-on-edge at rest" (CENSUS-REST-CLOSURE). The census reads
  every non-adjacent vertex–edge pair (`census.rs`
  `sweep_vertex_edge`), same loop included, backed by its record or
  refused `UnrecordedContact`.
- Tier 3′ admits "vertex-on-edge/vertex" and entirely coincident
  distinct edges as touches.

Against this, `docs/DESIGN.md` `[topology.tiers]` ("one region per
face": "Its cycles are simple and disjoint") and this row's acceptance
("edge interior against edge or vertex") refuse the same shapes.

**Census of what the arm refuses that the tree builds and holds legal**
(CI run 50450811699; local `cargo test -p topo --lib`):
- recorded point touches of a piece with itself:
  - `topo` `a_figure_eight_hole_cut_through_its_pinch` (two vertices at
    one place on two point keys, recorded v-v; two coincident edges
    along the pinch line, recorded edge–edge);
  - `vertex_on_edge_records::a_split_at_the_crossing_records_its_vertex_on_the_other_edge`
    (a vertex on an edge after the join);
  - `boolean::holdings_rows::a_face_parted_after_a_substitution_holds_the_tile_only_where_it_lies`
    (the keel tip's vertex on the brick's joined cap edge; left red on
    the PR, not disabled, since under options 1 and 3 it is no defect);
  - `sweep` `face_face_touch` ×4 (the rod-on-plate bridge's union);
- bodies other tiers refuse later, now refused at tier 3 first:
  - `a_face_inside_an_edges_wedge_refuses_at_tier_3_prime::the_keel_in_the_floor_refuses_at_tier_3_prime`;
  - `review_m3_pr6::r5_straddle_*`;
  - `review_s6_probe::probe_census_pair_e2e`;
  - `a_doubled_line_does_not_revert::a_sliver_corner_refuses_unrecorded_on_one_line_and_finishes_at_an_in_band_angle`;
- ε-thin planar faces the clearance door was asked about (restated in
  the PR):
  - `narrow_faces_rows`, `share_nothing_rows`' slit ring, the tongue's
    far-corner rows;
  - `sweep` `shell_cavity_embedded::the_curved_dumbbell_waits_on_the_offset_door_at_interval`;
- planar faces at the band's width that another gate admits on
  purpose:
  - `sweep` `review_blend_k_rk_probes` ×2: the extrusion's height gate
    admits a `K·ε` extrusion, and its side strips' opposite edges stand
    at the band's edge, so the arm escalates or refuses (`RKPROBE
    extrude=Err … LoopMeetsItself`);
  - `sweep` `a_rigid_turn_keeps_a_slivers_volume` (its sliver split
    refused, so the row stands down VACUOUS).
  Whether tier 3 escalates a planar face whose loop stands within the
  band of itself is a part of the same question: the ring arms already
  escalate a ring within the band of its outer loop.
- escalations at a shared end, an implementation gap of the PR rather
  than of the design:
  - `sweep` `bisector_nodes::a_pierce_with_no_recorded_branch_lies_flat_in_the_tangent_plane`
    and `band_open_mixed_chain_shapes::a_kinked_junction_refuses_chain_not_g1`
    (`curve_pair_span_past_reach_straddle` at a joint read at Interval);
  - `session_box_reach::line_and_arc_edges_in_the_box_read_their_exact_reach`
    (`curve_pair_pose_one_curve` on two arcs of one circle at the
    kernel limit).

**A pin the arm retires.** `sweep`
`a_profile_swept_along_a_chain_is_one_body::a_chain_whose_legs_meet_refuses_at_its_finish`
was pinned red (`work/lathe/self-overlapping-spines-build-and-validate.md`)
because the self-overlapping sweep finished. With the arm it refuses
`NotFinished`, so the pin reports that it passed. Every option below
keeps that refusal if the loop crosses itself rather than touches.

**Options** (not chosen here):
1. **Tier 3 refuses only what no record can back.** That is two edges'
   interiors crossing (the face overlapping itself), and perhaps a
   shared run with no shared end. A vertex on an edge, two vertices at
   one place, and coincident runs stay tier 3′'s, read against the
   records. The evidence above is a vertex inside an edge, so tier 3
   does not catch it. It is caught only where a gate runs the census
   on a body handed no record, which waits on
   `work/heldrecords/the-gate-raises-no-unbacked-meeting-until-the-census-reads-what-doors-build.md`.
   DESIGN's "its cycles are simple" is then read modulo recorded
   touches, and the sentence is re-worded.
2. **Tier 3 refuses every self-contact (the acceptance as written).**
   The producers stop leaving recorded touches inside one loop: the
   join keeps a vertex where its face's loop touches it, and a pinch is
   two vertices on one point key. That retires or rewrites the
   README's join and vertex-on-edge clauses and the rows above.
3. **Tier 3 refuses a self-contact no record backs.** It reads the
   records it is handed (`AtRestBody`'s) and refuses everything on a
   body handed none. Record reading moves into tier 3 from tier 3′, and
   the evidence's shape is caught wherever no record backs it.

**Where the build stands.** The arm did not land: PR 9602 merged only
this section. Its code is commit `54c359eddd` on branch
`restfront/planar-loop-simple`, a start for whichever option is chosen
(it reads pairs through `geom_brep::curve_pair::meet`, so line, circle
and ellipse edges need no new geometry). Its residue row (spiric, NURBS
and periodic edges) and the payload-rung row for its
`SelfContactUnread` type were not filed, since both follow the arm.
Whatever option lands has to treat pairs that share an end first (skip
line–line pairs, and conic pairs sharing both ends), or the escalations
above recur.

## The recommendation (2026-12-21)

Designer fork `restfront-loop-simple` (two designers, three rounds; fork-log row on the `[ev]` PR). Agreed:

- **Tier 3 refuses a crossing, and only that.** It reads crossing against touch from the face's sectors at every self-meeting of the surface boundary: `pinch_corner_errors`' reading, extended to a vertex on an edge's interior, two vertices on two keys, tangent interiors and shared runs.
- **Touches go to the gate.** Tier 3 hands each touch to the gate by the coincidence path (`census::unbacked`) and keeps no fact of it.
- **Undecided readings.** It refuses, undecided, an unreadable sector at a decided meeting, and (as today's means) a pair that shares no end whose meeting it cannot decide. Curved pairs sharing an end get the crossing reading only.
- **Distance is not tier 3's.** Nearness of parts that do not meet is the embedding question's.

`[topology.tiers]`' "its cycles are simple and disjoint" is re-worded on the PR. Ev is asked a second question: may two loops of one face touch? The split there is between one representation for a point touch, a touch between loops on the same terms as one within a loop, and neither. Ev's answer (2026-12-21): yes to the first question. The second is still open and is asked on its own PR; nothing below depends on it.

## Spec (2026-12-22)

The rule is DESIGN `[topology.tiers]`, "one region per face", as PR 9726
words it. This section is what the unit builds; it replaces the
Acceptance and the Options above.

- **The arm.** At every place a planar face's surface boundary meets
  itself other than at the vertex joining two consecutive edges, tier 3
  reads the face's sectors. Overlapping sectors refuse, typed, naming
  the face and the two parts. Sectors that lie apart are a touch. The
  places: a vertex on an edge's interior, two vertices at one place
  (one point key or two), two interiors tangent at a point, and a run
  two edges share. Two interiors crossing transversally always refuse.
- **One reading.** The sector test has one home: `pinch_corner_errors`'
  reading is extended or lifted, never copied. The pair search starts
  from `54c359eddd` (`crates/topo/src/loop_simple.rs` on
  `restfront/planar-loop-simple`), which reads pairs through
  `geom_brep::curve_pair::meet`.
- **A touch is handed to the gate** on the path a coincidence takes
  (`census::unbacked`), and tier 3 keeps no fact of it.
- **Undecided** refuses, typed: a meeting whose sectors cannot be read,
  and (today's means) two parts sharing no end where whether they meet
  is undecided. Parts that share an end are read for a crossing alone;
  they never escalate for being near each other at that end.
- **Rows.** The cone section above refuses at tier 3 with no record in
  hand. Each recorded self-touch in the 2026-12-19 census still
  finishes. An unrecorded touch refuses at the gate and passes tier 3.
  A recorded crossing refuses at tier 3. One row per place in the list
  above, both verdicts.
- **What goes red is the finding.** A door that leaves a same-face
  touch unrecorded is that door's defect: fix it if the fix is local,
  or else file it on its program and say so in the PR. Never weaken the
  arm for it, and never disable the row.
- **Files with the PR**: the residue (spiric, NURBS and periodic edges,
  and the curved-face half if `validate-tier3-curved-boundary-containment`
  does not hold it); the loop and ring escalations retiring together
  once the embedding question runs in `finish`; the extrude height gate
  admitting exactly `K·ε` against "more than K·ε apart".

Review tier: single FULL review. It is a new refusal on ordinary faces,
where a wrong reading refuses valid bodies.

## Closed (2026-12-24)

PR 9830 built the spec: `crates/topo/src/loop_crossing.rs` on line, circle
and ellipse edges, with the sector reading of the corner arm. A crossing
refuses `LoopCrossesItself`, a touch goes to the at-rest gate, and what is
not decided refuses `LoopSelfMeetingUndecided`. The residue has its own
rows: `the-loop-crossing-arm-skips-spiric-nurbs-and-periodic-edges` (P0)
and `a-curved-faces-loop-that-crosses-itself-passes-tier-3`.
