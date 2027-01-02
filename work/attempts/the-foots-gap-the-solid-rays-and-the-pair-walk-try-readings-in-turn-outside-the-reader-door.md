---
id: the-foots-gap-the-solid-rays-and-the-pair-walk-try-readings-in-turn-outside-the-reader-door
kind: issue
title: Foot::on_carrier, the point-in-solid rays and the Boolean's pair walk each try readings in turn outside the reader door, so their routes are on a leaf's record
status: dispatched
opened: 2026-12-05
priority: P1
cost: M
branch: attempts/pose-router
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
- The pose of a line and a conic (`geom-brep` `curve_pair::pose`'s
  `first_road`): whether a found meeting is all of them, read before the
  solve. **The door has no form for it**: a reading tried first, spliced
  where it answers and leaving nothing where it does not, before a longer
  one whose answer is a pose and no sign. `read_in_turn` records the
  question's escalation where no attempt answers, and hands back only a
  sign. So the site drops its own detached record, and under `probe` that
  record's samples with it.
  **An answering reading parts the lanes**: where a box straddles the
  first reading's threshold, `f64` answers and logs it and the box goes on
  to the solve, both reading the one meeting, and the records differ, so
  the leaf is refused as `Parted` and never bisected. Measured (PR 9951's
  second review, ε 1e-9): a line across a circle of radius 0.5 at 1.005 of
  the threshold's slope, boxed by a hundredth of it; pinned by `geom-brep`
  `found_meeting_rows::a_box_across_the_crossings_threshold_is_left_open`
  (its name since the two records became one, and the box is left open).
  With the first reading off the two records are equal there, though the
  solve's own routes part elsewhere. The census drops `meet`'s verdicts;
  `curve_face.rs` logs them. No document in the 1e-4 screens lost a
  certificate by it.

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
(`scripts/gates/reader-door-catches.sh`). These sites are held
against this row: a cast or an unanswered question by its site's
`// reader_door:` marker naming this row, a named item (`detached`,
`unlogged`, `check_unlogged`) by its site's
`#[expect(clippy::disallowed_methods, reason = …)]` naming it, a
ladder by `any-climb-pins`:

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
by the reader door's unit; its sites carry `// reader_door:` markers
naming this row). A ray that passes in band of an edge or a vertex
records the escalation (`side_at_infinity_edge`, `_edge_span`,
`_vertex` under the aimed rows; the point-in-solid rows likewise) and
is then read as meeting the edge, half a crossing per face
(`[verdicts]`). Inside the side reader's door such a ray answers, and
the escalations it caught are recorded beside the answer, so a leaf
holding one bisects as it did before the door (see "Measured" below).
On the tilted cut this is the whole difference: with the answering
ray's escalations dropped (the M20 prototype) the cut certifies at
±0.025 and ±0.05 in 2 and 4 leaves; kept, as the door keeps them, in 4
and 8, as before the door. A reading in band of an edge wholly over the
box is a definite "meets" by `[verdicts]`, and only one that straddles
the band's edge is undecided: read that way at the walk, those leaves
certify soundly.

**What the census cannot see, and this row holds**: the Boolean's pair
walk. Its route is taken on DECIDED comparisons of boxes (a pruning
query handing on candidates, `k_stats::mark_candidates`), no undecided
outcome is caught there, and M20-pruning measured that the route
differs between `f64` members too. The census's shapes name catches of
undecided outcomes; a route chosen by decided readings that differ with
the parameter is out of their reach and is this row's to argue.
(BOXFINISH reader-door lane)

## Measured (the reader door's unit, 2026-12-06): an attempt that answers past a reading its own walk caught

The door records, of an answering attempt, its escalations and nothing
else: the leaf bisects, as before the door. A first cut took the ruling
"an attempt whose frame holds an escalation has ended undecided,
always": it dropped such an answer and read the next attempt. Measured
`f64` behaviours of that rule, on plain bodies, no box:

- `sweep` `spline_subtract_intersect_census::a_cavity_with_its_spline_walls_unreversed_is_refused_at_the_gate`,
  at ε 1e-6, the witness ε and 1e-12: the rays across the flipped
  spline walls were dropped, the volume read the shell's role instead,
  and the at-rest gate ACCEPTED the wrong-sense cavity (main refuses it,
  `SolidOuterShells`).
- `sweep` `revolve_axis_gaps::a_kink_in_a_pocket_has_the_outer_loops_reading`:
  the revolved body no longer finished (a shell's role unread, its
  volume's sign in `[0, 1.9e-9]` m³).
- `topo` `shell_role_reader::a_needles_orientation_through_the_structural_doors`:
  every needle 21ε across, and the end aims of the inside-out needles
  10.5ε to 15ε, stopped reading their side.

Answers read past a caught reading, over editor-core's suite (counted
under the first cut, by the first escalation in the attempt's frame):
`curve_foot_polish` 78 and `period_near_mark` 32 (choices, F32 and
F31: no outcome is a reading, and the door now hands neither on),
`side_at_infinity_edge` 10, `spline_face_line_winding` 5,
`curve_carrier_clear` 4, `spline_face_past_the_band` 1; in topo the
needle's `side_at_infinity_vertex` and `_edge`. The sites that catch
the readings that remain carry `// reader_door:` markers naming this
row: `solid_contain`
`edge_meets` (2) and `vertex` (1), `solid_contain::curved_edges`
`passes` and `fold`, `geom::curves::on_carrier` `walk_kept` (2),
`curve_face::line_patch` `within`, `curve_face::spline_face`
`isolate`. (`line_patch::row_parity`'s winding reaches its catch
through a closure, which the census does not read.) Which logged
catches run inside an attempt is a measurement, not a shape: a new one
shows only as a rise in its file's count against the merge base.

**The design question this row now holds**: whether such an attempt
has not answered (the walk's in-band readings read as decided where
they are wholly in band, first), or (B) stands and E6's sentence is
re-worded, or something else. On the tilted cut it is the whole of the
leaf-count difference (2 and 4 leaves against 4 and 8).
(BOXFINISH reader-door lane)

## Another reader of this shape: the pose router (pose-rate, PR 8458, 2026-12-06)

Beside the three this row's title names, `curve_pair/pose.rs` `route`
(two lines, and a line against a conic's plane) reads the parallel
margin (`curve_pair_pose_parallel`), then the projections' gap
(`curve_pair_pose_gap`), then the tilt (`curve_pair_pose_tilt`).
- It acts only on a Positive parallel reading. Every other outcome goes
  on to the gap and the tilt.
- So a parallel reading in band leaves its escalation on the node even
  where the gap or the tilt then decides the route.
- Any continuous margin crosses the band at some angle when the offset
  is zero, so no pad removes this.

It is readings tried in turn in E6's sense. Under the door's rule as it
stands on `boxfinish/reader-door` (an attempt that answers keeps its
escalations; an abandoned attempt leaves nothing), the parallel and gap
attempts abandoned where the tilt answers leave nothing, which is
exactly the remainder below. Two things keep it from going through
`read_in_turn` as that stands:
- the door answers a `Sign`, while the router's answer is a four-way
  route (Crossing and Level carry a candidate), so it needs an answer
  recorded whole;
- the tilt has to be the last attempt.

**Measured** on PR 8458's head (the sharp-rate form), `--profile ci`
fast sets. These are the parallel escalations `route` leaves, by caller
and by what decided the route after.
- The two-conic plane screen now records under its own name,
  `curve_pair_pose_plane_apart`, so these counts are `route`'s alone.
- Main's form left 725, 338 and 640 in the same suites.

| suite | two lines | line and plane | decided later: Crossing / Apart / Level | refused anyway |
|---|---|---|---|---|
| `geom-brep` | 653 | 29 | 491 / 15 / 13 | 163 |
| `topo` | 197 | 68 | 166 / 21 / 2 | 76 |
| `editor-core` | 20 | 0 | 0 | 20 (the two `asm_r2b_assembly` in-band rows, by design) |

- Angles: mostly under 3° (near-parallel pairs whose offset is in band;
  627 of `geom-brep`'s are `curve_face::window_fuzz`).
- 3°–30°, the in-band zone of a meeting pair (`−2·rate·e`).
- 5 at about 90°: pairs whose offset is itself 2–3 `E`.
- In all, 708 of the 967 were decided by a later read of the router.

### N-1: a pair meeting at an end of its overlap (pose-rate review, 2026-12-12)

For any two coplanar lines whose crossing sits at an end of the
overlap, the offset at the overlap's middle is exactly `s·L/2`. So the
parallel margin is exactly `−rate·(ρ + 2e)`, whatever `L`. Every corner
and every tee (a span leaving another's interior at its start) reads in
band between 2.9° and 29.9°, and leaves a parallel escalation on the
log. Main's `1/c` slack read them Negative with a clean log. Measured,
unit spans, the same at `f64`, `Interval`, `Sym<Interval>`, `Dual<f64>`
and `Dual<Interval>`:

| angle | corner (two spans leaving one point) | tee (from the other's interior) | main, both |
|---|---|---|---|
| 1°, 2°, 2.8° | Zero | Zero | Negative |
| 3°, 5°, 10°, 15°, 20°, 25°, 29.5° | **in band (escalation)** | **in band** | Negative |
| 30°, 31°, 45°, 60° | Negative | Negative | Negative |

The pose is Generic on both trees throughout: the tilt decides the
crossing after.

**In the suites** (per-call differential, PR 8458's head against main's
form, `--profile ci`):
- The head logs a parallel escalation where main logged none in 6
  `route` calls in `geom-brep`, 75 in `topo` and 0 in `editor-core`.
- A later read of the router decides all 81: Crossing 76, Apart 5.
- The reverse (main escalated, the head does not) is 11, 170 and 582.

**Why not fixed inside the pose unit.**
- The margin of a pair that meets at an end of its overlap is a
  function of the pad alone, so any continuous pad leaves some band of
  angles in band.
- A second, cheaper read of `offset − rate·L/2` first would decide
  these pairs Zero, but it adds its own band, between `z` and `E`, for
  steep near-miss pairs that the head now reads Negative cleanly. That
  trades escalations rather than removing them.
- This row's fix removes it: the router's parallel and gap attempts are
  abandoned where the tilt answers, so they leave nothing.

- 2026-12-13 — behind the tilted cut's Boolean parting there is a census difference too (gather-taker-census lane, logging every `Parted` leaf of `a_tilted_cut_with_a_pocket_parts_and_is_never_a_flip` on main `35c989ba91`). At the second subtract (node #96) the leaves' records hold 58 `pm_census_*` entries against the witness's 48. The parting is still read at `bool_vertex_face_side` / `plane_eq_parallel` (record index 864), before any census entry. At the first subtract (#57) the census counts agree (24 and 24). So once this row's readers record their answers alone, #96 may still part, at the census. Whether those 10 entries are the census's own attempts under each sign (`censusread`'s `a-census-edge-face-pair-leaves-its-attempts-under-each-sign-of-an-undecided-residual-on-the-record`) or a question the box lane asks and `f64` does not, nobody has read yet.

## The tilted cut with both doors (traced, 2026-12-13)

On `boxfinish/read-door` (main with the parted gate, `d455d5381b`)
merged with the reader door's `653fe28eb3`, the tilted cut
(`a_tilted_cut_is_read_through_the_door_interval::tilted_cut`, lift 0.5)
is refused `Parted` at the subtract (node 57), step 1658, at ± 0.05 (the
root) and in both halves at ± 0.1; with the read door shut on the same
tree the reader door alone certifies both whole (8 and 16 leaves). At
step 1658 the Boolean's glue query `bool_glue_pairs` hands on one more
face pair (candidate 2) over the leaf's box than at the witness's
point; the leaf's record then runs 16 steps longer and agrees again
(`plane_eq_parallel` …). Every step before it agrees: the read door
decided 18 asks on the root's path (`bool_join_nearest` 6,
`side_at_infinity_edge` 5, `side_at_infinity_winding` 4,
`curve_face_end_run_at` 2, `point_in_loop_advance` 1), each first-order
and definite, each the witness's sign, every member agreeing. The door
carries the root leaf to the glue query; with it shut the root splits
on an undecided margin first and the narrower boxes miss the pair. This
row's pair walk is the cause. The same holds on `boxfinish/read-door`
alone at main `231e87eb8c`: ± 0.1 parts in both halves, ± 0.2 in three
leaves (three certify), and the ± 0.4 drive's leaves `[-0.1, 0]`, `[0,
0.1]`, `[0.1, 0.2]`, `[0.2, 0.3]` each part at step 1718 at the same
query, where main certifies all of them.

**Acceptance for this row's pair walk**: the tilted cut certifies whole
at ± 0.05, ± 0.1 and ± 0.2 and the four ± 0.4 leaves certify, with the
read door open (`editor-core`'s
`a_tilted_cut_is_read_through_the_door_interval::the_cut_parts_at_the_subtracts_glue_query_where_the_door_carries_it`
and the `± 0.4` row's `parted_at_the_subtract` assertion, which pin
today's `Parted` leaves and turn red when the walk stops parting them).
(BOXFINISH read-door lane)

**Masked, not met, on main `eb7d6574d6` merged into
`boxfinish/read-door` (2026-12-19)**: with the read door open the
drive certifies the tilted cut whole at ± 0.05 (3 leaves), ± 0.1 (6)
and ± 0.2 (12), and no leaf is refused `Parted`, but the parting is
still there. Built once over its whole ± 0.05 box, the subtract's row
holds 4,475 decisions against the witness's 4,467, first differing at
1739 (one face pair more, this row's parting), and the subtract now
also carries an undecided `positive_volume_exact` over the box. The
drive reads a leaf's escalations before it compares its vector, so it
bisects that leaf and never compares it, and the narrower leaves do not
hold the extra pair. The acceptance above is therefore **not** met: the
pair walk still hands on the extra pair. `editor-core`'s
`a_tilted_cut_is_read_through_the_door_interval::review_the_cuts_root_leaf_parts_at_the_subtract_its_volume_check_decided`
records the latent parting (red when the walk stops handing on the pair,
or when the volume check is decided and the parting reaches the
verdict again); `where_the_door_carries_the_cut_to_the_subtract_each_leaf_certifies_or_parts_there`
and the ± 0.4 row's `parted_at_the_subtract(..) == []` pin the drive's
outcome only, so a parting that bisects shows there only as their leaf
counts moving. Which change on main put the volume check ahead of the
comparison is not identified: the candidates `27383bda07`,
`c847ccb5d1`, `8c656e40ff`, `ef6bde9b94` and `dd3031e8da` all lie
between main `231e87eb8c` and `eb7d6574d6`, and the 829 merges between
them were not bisected. (BOXFINISH read-door lane)

- 2026-12-20 — moved from BOXFINISH to ATTEMPTS by the track split (BOXFINISH log, 2026-12-20).
- 2026-12-20 — **The read door (PR 8459) sends the pocket's certified
  leaves into this row's parting.** Measured by BOXFINISH's nightly-1220
  lane (`boxfinish/nightly-1220`) on main `984fda1259`, at every ε
  row: `editor-core`'s
  `a_tilted_cut_with_a_pocket_parts_and_is_never_a_flip` drive (lift
  `-0.1 ± 0.2`, 64 leaves) certifies 16 leaves with the read door shut
  (`SymRules::read_door` off) and none with it open. With it open the
  leaves part at the glue query (`Parted … Mark bool_glue_pairs`): 55 at
  the pocket's subtract and 3 at the cut's at the default ε and 1e-12,
  where with it shut 20 and 10 part. No leaf is a flip in either
  session. The door decides margins the interval reading left
  undecided, so those leaves read on into the pair walk and meet the
  extra candidates this row names. The row is re-cut to pin both
  sessions (door shut: the old 16/32/16; door open: no leaf certified,
  at least 32 parted). Its module doc already says it goes red when the
  pair walk records its answers alone. (BOXFINISH nightly-1220 lane)
- 2026-12-21 — **Six live reproducers of the pair walk's parting**
  (BOXFINISH, PR 9719). Check 7 now reads the volume's sign at an
  enclosing scalar off the role walk's own sum, through the read door,
  so it decides the tilted cut's subtract volume over a box. Until now
  that check was undecided there; the drive bisected the leaves on it
  and never compared them with the witness. Now the drive compares
  them, and every leaf below is refused `Parted` at a subtract's
  `bool_glue_pairs` query. No decision turns and no leaf is a flip.
  `editor-core` rows, before → after (ε 1e-9; 1e-6 where it differs),
  each re-pinned to the after counts, which go back to the before
  counts when this row closes:
  - `a_tilted_cut_is_read_through_the_door_interval::where_the_door_carries_the_cut_to_the_subtract_each_leaf_certifies_or_parts_there`:
    certified/parted ±0.05 3/0 → 0/1; ±0.1 6/0 → 0/2; ±0.2 12/0 → 3/2
    (3/3 at 1e-6).
  - `…::review_the_cuts_root_leaf_parts_at_the_subtract_its_volume_check_decided`:
    the subtract's `positive_volume_exact`, undecided over ±0.05 → decided.
    The drive: certified 3 → certified 0, the root leaf parted.
  - `…::the_tilted_cuts_certified_set_ends_short_of_its_real_change`:
    ±0.4, parted at the subtract 0 → 4 (5 at 1e-6).
  - `a_tilted_cut_read_on_a_later_aim_certifies_whole::a_tilted_cut_at_narrow_widths_certifies_or_parts_at_the_pair_walk`:
    door open, ±0.05, certified/parted 3/0 → 0/1.
  - `…::a_tilted_cut_read_on_a_later_aim_certifies_shut_and_parts_with_the_door_open`:
    door open, ±0.2, 12/0 → 3/2 (3/3 at 1e-6).
  - `a_tilted_cut_with_a_pocket_parts_and_is_never_a_flip::the_leaves_that_differ_are_parted_and_none_is_a_flip`:
    door shut, certified/parted/budget 16/32/16 → 16/35/13.
  Priority and status left as they are. (boxfinish/plate-past-the-junction lane)
  *These counts are back, or better, with PR 10503:* door open, nothing parts,
  and ±0.05, ±0.1 and ±0.2 certify whole in 1, 2 and 5 leaves (6 at 1e-6).
- 2026-12-22 — **Four more readers of the kind, in the at-rest census's
  region readings** (BOXFINISH, PR 9751, by reading). `chart_region`'s own
  question, the matched trims, the region walk and the interior witness, is
  behind the door now, so an escalation it records is of a pair it does not
  answer. Its callers in `crates/topo/src/census.rs` go on from that:
  - `pair_verified` asks the pair in one frame order, then the other;
  - `same_side_overlap` asks both orders and answers on either, then reads
    the faces themselves (`face_interiors_meet`) where the walk refused at
    a shared boundary or at an arc;
  - its caller reads `face_interiors_meet`, then `faces_apart`, past a
    region door that escalated.

  Each can answer with the region door's escalation left on the node. They
  did so before PR 9751 too, on the walk's own escalations. Not measured to
  bisect a leaf. (BOXFINISH chart-region-tilt lane)
- 2026-12-23 — **The tilted cut no longer shows the pair walk's parting**
  (READREACH, `readreach/one-view-of-ends`). The boxes the glue query
  meets stand on the points' ends, which over a box are now their
  expressions' and no longer reach a face pair the witness's do not. The
  walk itself is unchanged: it still records what each reading tried, so
  a leaf whose boxes do meet one pair more still parts. At ε 1e-9 the
  cut certifies whole at ±0.05 (1 leaf), ±0.1 (2) and ±0.2 (5; 6 at
  1e-6), none parted, and the rows named above are re-cut (three renamed:
  `the_cuts_root_leaf_hands_on_no_pair_more_than_the_witness`,
  `a_tilted_cut_at_narrow_widths_certifies_whole`,
  `a_tilted_cut_read_on_a_later_aim_certifies_whole`). The reproducer
  that is left is the pocket
  (`a_tilted_cut_with_a_pocket_parts_and_is_never_a_flip`): door open, 20
  leaves certify and 25 part (10 and 26 at 1e-6), where none certified;
  door shut, as before. Its leaf `[0, 0.2]` certifies across the route
  the members change at 0.1: nine members of each of the 20 leaves are
  the witness's body, and past 0.1 their record is not the witness's.
  All of this was read without PR 9799, with which the cut and the
  pocket certify nothing
  (`main-red-a-near-surface-search-leaves-its-probes-on-the-log-so-the-tilted-cut-certifies-nothing`).
- 2026-12-23 — `design` cleared: the question this row held (an attempt that answers past a reading its own walk caught) is answered on PR 9097 (Ev, 2026-12-14), and `the-reader-door-keeps-an-answering-attempts-escalation-where-one-is-a-kernel-defect` and its three blockers build the answer. (BOXFINISH solid-rays lane)
- 2026-12-23 — **behind the door now** (`work/boxfinish/a-scheduled-ray-set-aside-over-a-box-leaves-its-steps-on-the-record.md`): every ray of `topo::ray_walk::walk`, which are the point-in-solid rays and, through the same driver, `point_in_loop`'s and the arc loop's, the chart region's, and the sphere, torus and ruled regions' rays and paths. **Still outside it, and this row's:** `Foot::on_carrier`'s gap; the Boolean's pair walk; `splitting::containment`'s held runs in `hit` and `read` (an arc's turn and carrier, not the rays); the pose router (`curve_pair/pose.rs` `route`); F24 and F25. The boundary pre-passes ahead of the rays (`ray_walk::on_boundary`, `region`'s `on_boundary`, `solid_contain::point_in_faces`) are ladders, held by `a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node`. (BOXFINISH solid-rays lane)
- 2026-12-23 — **the pair walk's route differs between members of certified leaves** (PR 9850's review): with the read door shut, in 17 of the 18 leaves the tilted cut with a pocket certifies, sampled `f64` members part from the witness at `bool_glue_pairs`, on which face pairs it hands on, under the old ray walk too. The leaf's record matches the witness's where its members' do not; the members' bodies are the witness's. The check: `review_members_of_every_certified_leaf_are_the_witnesss_body` at `99cd84e165` on `review/solid-rays-1`. (BOXFINISH solid-rays lane)
- 2026-12-23 — **The foot's gap and the point-on-span reading are behind
  the door** (BOXFINISH,
  `a-point-past-a-spans-end-leaves-its-carriers-reading-on-the-record`):
  `Foot::on_carrier`, `Span::read` and `Span::place` each record their
  answer once, and `splitting::containment`'s `hit` reads the carrier no
  more. `curve_pair::span`'s `place_root` and `clear_by` stay outside.
- 2026-12-23 — **Three corpus variables lose a certificate to the
  Boolean's search for a separating direction** (BOXFINISH, measured on
  main `de4d9a3f9c`, one variable moved, half-widths 1e-2 and 1e-3 alike):
  `boss_union` 1 and 5, and `die_pips` 7. The leaf decides everything and is
  refused as parted, with more decisions than its witness and none missing,
  all `bool_pair_gap` Negative: three more in `boss_union`, one in
  `die_pips`. `separating::apart_by` tries the pair's directions in turn and
  records each that does not part it, so a leaf that tries more of them
  holds more (read, not traced).
- 2026-12-23 — **The same shape at the at-rest census is closed**: a pair
  that its passes read clear leaves no record
  (`geom_core::k_stats::read_candidate`,
  `a-leaf-that-decides-everything-is-refused-parted-on-a-candidate-list-its-halves-agree-on`).
  The Boolean's searches were left out of it, since they steer what is
  built: `REDUCE_EDGE_FACES`, `GLUE_PAIRS`, `SECTION_PAIRS`, `NODE_PAIRS`
  and `point_touch`'s `PAIRS`, with `separation`'s two and the blend's
  `STRIP_FACES` (by reading). What a caller of that door owes is that no
  reading taken for one pair is kept for a later one to use.
- 2026-12-24 — **Cut in two (ATTEMPTS).** The pair walk is
  `the-booleans-pair-walk-leaves-its-route-on-the-record-so-a-decided-leaf-parts`.
  This row keeps the readers that catch an undecided reading outside the
  door: the pose router (`curve_pair/pose.rs` `route`), the line and
  conic pose's `first_road`, `splitting::containment`'s held arc runs in
  `read`, `profile::seg::read_back_arc` (F24), `census::span_charge`
  (F25), and the census's region callers (`pair_verified`,
  `same_side_overlap` and its caller). "The door has no form for it" was
  written before `k_stats::read_in_turn_with`, which records an answer
  that is more than a sign. **Letter M, single and full**: each site is
  small, but whether its answer is recorded whole takes more than reading.

## A way to cure `first_road` (BOXFINISH, 2026-12-24, reasoned from the code and not run)

PR 10287 adds three roads read by `first_road` (`EdgePairPose::TouchZero`,
`RootSide`, `PastEnd`, with `Bend`), and the class with them: on one reviewer's
harness 22 boxes in 20,000 leave a record that parts from their member's, where
main has none, and no count of meetings differs.

**A road asked by `k_stats::prove` or `param_order` is read against the least
band, so an `f64` margin always answers it, yes or no** (but for an exact zero). Undecided there
means a box that straddles, which a smaller box settles. So the road's three
outcomes should leave three things: the answer, its record; a proved "no",
nothing; undecided, its escalation. The leaf is then bisected where it is now
refused as `Parted`. It is the answer that PR 10372 gives for the witnesses of a
run: a reading that decides which points are read next is superseded for the
answer and not for the record.

To check before it is built:

- a road read against the pair's own band (`Place::Past`, by `place_param`)
  can be undecided at `f64` too, so handing on its escalation could refuse a
  pair that answers;
- a margin that is zero by structure straddles at every width and would never
  settle (a meeting exactly at an extreme under `RootSide`);
- what it costs, in leaves, a box whose member takes the longer road as well.

## The tilted cut with a pocket is red again on main (2026-12-24)

`a_tilted_cut_with_a_pocket_parts_and_is_never_a_flip::the_leaves_that_differ_are_parted_and_none_is_a_flip`
fails on main `e9cd8c59b6` at the default ε, door shut:
certified/parted/budget reads 18/31/15 where the row pins 18/33/13. The
receipt is as pinned (18 certified, 46 refused, 63 splits), no leaf is a
flip and the box is not contained. So two leaves that parted at the glue
query (`bool_glue_pairs`) are refused for the budget instead, undecided at
the pocket's subtract (node 96). The row's doc expects leaves to go back
to the budget when this row closes, and it has not closed, so the pin is
left as it is.

The pin came with PR 9850 (`b524708597`, 2026-12-23). Which merge since
then moved the two leaves is not found, and neither is which two they are.

    cargo nextest run -p editor-core --ignore-default-filter \
      -E 'test(the_leaves_that_differ_are_parted_and_none_is_a_flip)'

- 2026-12-24 — **The pose router is behind the door** (pose-router lane,
  PR 10567): `EdgePairPose::StandsApart` (with `EndToEnd` beside a no),
  `RunsLevel` and `StandsOff` are each recorded once. **Its tilt does not
  answer for its margins**, as "Another reader of this shape" above proposed:
  a pair can stand apart and have a definite tilt too, so over a box that
  holds both a crossing would be recorded where the witness recorded "apart",
  and the leaf refused where it bisects today. Such a box keeps the question's
  escalation.
  - **No document yet shows a boxed shallow corner certifying because of
    this.** At `f64` a rod cut on a slant and reunited drops from 24
    escalations to none; its box build did not finish in 15 minutes. The
    review found a document that reaches the router over a box (a rod less a
    tool whose slanted wall pivots on a boxed length, caps flush), but every
    tilt read there was exactly zero and nothing certified.
  - **Two lines still part before the router's tilt, by reading and not
    measured.** `beside` (PR 10360) decides on the offsets at the overlap's
    ends whether the tilt is asked at all. A box that leaves such an offset
    open goes on to a crossing by the tilt, where a member crosses by its
    offsets, so the two records differ and nothing is undecided. `beside`
    carries the ladders row's marker.
  - `pose.rs`'s `put` can become `k_stats::asked` once PR 10501 has landed:
    its readings leave their own escalations on the attempt's frame, which is
    what `asked` reads the refusal off.
- 2026-12-24 — **The rest is behind the door, and `first_road` is cut out**
  (pose-router lane):
  - **`containment`'s arc turn** asks whether the arc winds past a whole turn
    (`LoopRead::ConicWound` and its like), one answer for short, whole and
    short by the sup alone.
  - **F25** is a choice between two sound ways to read one question, so it is
    the question that went behind the door: `collinear_overlap` asks
    `CensusRead::EdgesShareRun`, and the charged names leave the record.
  - **F24** is no reader of this kind. `read_back_arc` returns at once at an
    exact scalar, so no box has a record to part from. Its site says so.
  - **The census's region callers**: `pair_verified` asks
    `CensusRead::RestsOverArea`; `same_side_overlap` and `aligned_area` ask
    `CensusRead::SharesInterior` in one body, and so does `one_record_overlap`,
    which the note of 2026-12-22 does not name.
  - **A refusal of the whole question ends a region caller's**, in either
    frame order: no reading is asked past a torn arena or any other refusal
    that aborts a ladder, and it is what is reported.
  - **`first_road`** is
    `a-pose-that-asks-whether-the-found-meetings-are-all-leaves-which-road-answered-on-the-record`,
    with the two readings PR 10340 added beside it.
  - **Still marked with this row's id**, and other units' to cure: the
    readings measured inside the side reader's attempts (`solid_contain`,
    `curved_edges`, `on_carrier`, `line_patch`, `spline_face`), `one_foot`'s
    three held runs, and `span`'s `place_root` and `clear_by`. This row
    closes when they go or are given rows of their own.
