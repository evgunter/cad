---
id: conic-pairs-on-the-value-moved-two-band-edge-refusals-and-boss-unions-section
kind: issue
title: PR 7354 (conic pairs on the value) moved two sweep band-edge refusals and boss_union's section, unjudged; the sweep rows are held red and the editor-core pins hold the move
status: closed
opened: 2026-11-23
closed: 2026-12-17
priority: P1
cost: M
refs: [main-red-eleven-editor-core-and-sweep-rows-moved-on-main-after-c390e1f9, 7354]
pr: 9526
branch: sectcone/judge-7354-moves
---


PR 7354 (`sectcone/conic-pairs-on-the-value`, merge `4a94f7109b`)
moved five rows that its own body does not name. They were found and
bisected by BOXFINISH in
`work/green/main-red-eleven-editor-core-and-sweep-rows-moved-on-main-after-c390e1f9`.
None of the five has been judged. GREEN U18 closed that row on
2026-11-23 and left the judgement here. Three of the rows are held
pins and two are pinned red, so main is green on all five. Each pin
cites this row, and each goes when this row is judged.

## The two `sweep` rows: refusals that changed kind at the band edge

Bisected on hosted CI. Both rows pass on `4a94f7109b^1` (`5ea1ac0a70`,
run 45312853278) and fail on `4a94f7109b` (run 45312883535). On main
`a433ff83d6` (run 45307943329) they fail with the same text, at the
default ε.

- `sweep::all bisector_nodes::the_near_node_poses_at_the_witness_band`
  (default ε only, because the row stands down at any other).
  At δ = 1e-8, the cell `A's cap, direct (B, A), ∪` used to build, or
  refuse with its rim's placement escalated (`Containment`). It now
  refuses as
  `Err(Euler(RebasedCarrier { edge: EdgeKey(15v3), error: Escalated { check: TransversalityArm, sample: 1, … margin 9.999999911469715e-9 …, predicate: Some("dihedral_arm_wedge") } }))`.
  Two questions are open. Is a dihedral arm read at a margin of δ the
  right refusal at the escalation edge? And should it reach the
  Boolean as an untyped Euler error, rather than as a
  `BooleanError::Escalated` decision?
- `sweep::all section_end_poses::a_section_end_at_the_band_edge_refuses_as_the_inputs_at_the_boolean_and_its_lever_builds`
  (default ε and 1e-6; it skips at 1e-12). The row's Boolean poses
  used to refuse at the join as
  `JoinError::SectionEndEscalated { reading: SquareToAxis }`, with its
  question and lever. In every op and order they now stop earlier, as
  `Escalated { decision: Coincidence(Section, Moot) }`. The predicate
  is `curve_carrier_gap` (margin ≈ t) on the square box and on one
  order of each 1e-6 wall tilt, and `pc_axis_plane_parallel`
  (margin ≈ 2t) on the rest. The pin's `MOOT_AT_THE_SECTION` table
  holds every line. The refusal now carries no section-end reading and
  no lever, so the row's lever half (the face square, or clearly off
  square) is not reached at those ε.

**Held:** each row runs under `test_utils::pinned_red::row` at the ε
where it is red. The pin names main's stop, with the margins. At the
other ε each row runs as written.

## The three `editor-core` pins: `boss_union`'s section, re-seated

Read from 7354's diff, not shown: `boss_union`'s section circle is
seated again per carried component, the same re-seating 7354 states
for `mesh`'s `route_rows`. CIW's PR 7501 pins it twice:

- `seat7_sweep_lowering::the_sweep_documents_evaluate_to_their_committed_digests`'s
  `boss_union` digest, `0x8d66_5160_109c_0ae9`;
- `m10_p_fence::the_interval_corpus_holds_sectcones_move_unjudged`, the
  id-masked `Interval` corpus. That pin also carries PR 7299's narrowing
  of `cut_cylinder`, which GERM has judged.

The third row, `revalue_corpus::revalue_boss_union_apart_to_its_parting`,
read `(2390, 3856)` after 7354. Later merges have re-cut its pin twice,
to `(2399, 3856)` (`aca51efe7e`) and then to `(2372, 3856)` (PR 7396's
least-turn re-pin), so 7354's part of the move is in that pin
unjudged too. The row is red on main again for another reason: PR
7411's re-valuation drift,
`work/green/main-red-revalue-corpus-carrier-and-witness-on-surface-drift-since-7411`.

**Owed:** judge each move. Where the new answer is right, re-pin with
the reason, and drop `pinned_red` where it is used. Where it is wrong,
fix the reader. Reproduce with
`cargo nextest run -p sweep --ignore-default-filter -E 'test(=bisector_nodes::the_near_node_poses_at_the_witness_band) | test(=section_end_poses::a_section_end_at_the_band_edge_refuses_as_the_inputs_at_the_boolean_and_its_lever_builds)'`.
Each pin then fails with "and it passed" once its row is fixed.

## Note (2026-12-01, GERM U4c, PR 7818)

`m10_p_fence::the_interval_corpus_holds_sectcones_move_unjudged` was
re-taken for U4c, where the planar lane reads `cross`. 152 points in
eight documents moved. Every one is now an enclosure inside the one it
had, and no outcome or `f64` bit moved. SECTCONE's move stays in the
pin, still unjudged.

## 2026-12-07 — the split's sibling is red at 1e-12 too (reported by HELDRECORDS' split-escalation-typed lane, PR 8726)

`sweep::all section_end_poses::a_section_end_at_the_band_edge_refuses_as_the_inputs_at_the_split_and_its_lever_builds`
is red on the slow set at ε = 1e-12. It refuses `SectionEndEscalated` at the
join (`carrier_on_surface_1`, margin 1.0000000000001e-12). It fails the same
way on main dd11fe763 (hosted probe run 47904850823) and on PR 8726's head
(run 47904868636), so PR 8726 did not cause it. No other row names it. It
looks like the same band-edge pose as this row's Boolean sibling, read at
the split's door, so it is noted here rather than filed apart. Whoever takes
this row should judge both.

## 2026-12-17 — judged (SECTCONE, `sectcone/judge-7354-moves`)

Measured on hosted CI with the pins lifted and each refusal's raising
site printed (probe runs 49991823472, 49991826934, 49991830396 and
49994567432 on `sectcone/judge-7354-moves-probe*`), and boss_union's body
dumped at `5ea1ac0a70` and `4a94f7109b` (runs 49995586393, 49995589819).

- **The Boolean section-end row: two moves, one wrong in type.** PR 7354
  reads the plane × cylinder section over the operation's region. Two
  refusals now come before the join's section-end reading:
  - `curve_carrier_gap` (margin ≈ t; the square box, and the `ab` order of
    each 1e-6 wall tilt). It is raised at `join::germ_branch`, where the
    carried lane reads the pierce site against the stood-in rim circle
    (`PlaneCylinderSection::Rim`, used when `pc_rim_alignment` reads
    Zero). The refusal is right: it is the same tilt, read as a residual
    off the stood-in circle. Its type was wrong. `site_refusal` handed it
    on as `Coincidence(Section, Moot)`, which dropped the square-to-axis
    reading and its lever. Fixed in the reader: `join::carried_site_refusal`
    types a site's gap off a stood-in rim (`curve_carrier_gap`) read in
    band as `SectionEndEscalated { SquareToAxis }`, named on the plane's
    face, the type `chord_join::section_pin_refusal` gives the same
    reading at the join. It is gated by the same test
    (`chord_join::input_miss`): a point margin or a terminal sliver, on
    a circle whose resolution is within the band's `ε/K` share. A
    straddling or poisoned reading, and every other site predicate
    (`curve_carrier_straddle`, `section_site_foot_bend`,
    `section_site_foot_along`, `section_site_at_node`), stay the
    section's coincidence. Only `germ_branch` reads sites through it: a
    segment's seat (`carried_seats`) and a germ's foot (`carried_foot`)
    re-read sites a branch read at the germ's mint, and the review's
    traces and mutants showed neither reached (removing either wiring
    left every row green), so they keep `site_refusal`. The unit rows
    `join_stood_in_circle_rows` pin the plane's face in both orders, a
    tilted plane passing through, and each excluded kind passing
    through. No row poses a rim at `Interval`, where a straddling gap
    could arise, so the rows pin the excluded kinds with stated
    escalations rather than a reached pose.
  - `pc_axis_plane_parallel` (margin ≈ 2.03·t; the 1e-9 wall tilts, and
    the `ba` order of the 1e-6 ones). It is raised at
    `join::section_unbuilt`, on the wall face × cylinder pair, not the
    row's own pair. The wall face `x = 1 + dd`, turned `t`, leans `t` off
    the axis. Levered across the region, that tilt is in band under C3,
    so this refusal is right. The row now pins these poses in its
    `WALL_FIRST` table, each with its margin. The lever these poses get
    (`MEET`) is the open HONEJOIN item
    `the-germ-frames-in-band-angle-rungs-offer-a-proximity-lever`, and
    this door's poses are added to it as evidence.
  The lever half builds in every pose at every ε. The row passes at 1e-9
  and 1e-6 unpinned (runs on this branch below).
- **The split row at 1e-12: right.** Only `t1e-12 d1e-9` reads otherwise.
  It refuses `SectionEndEscalated { SquareToAxis }` with
  `carrier_on_surface_1`, margin ε·(1 + 1e-13). That is the stood-in
  circle's surface residual read at a sample before the end pin is read,
  and `section_pin_refusal` types it as square by design. The row now
  accepts the carrier predicates beside the end-pin predicates.
- **The near-node row: right.** 7354's `RebasedCarrier … TransversalityArm`
  is now raised at the mint as `Join(Euler(DescriptionUncertified {
  TransversalityArm, dihedral_arm_wedge }))`. At A's cap δ = 1e-8 the
  cap's plane cuts a `2δ` chord on the other wall, and
  `dihedral::at_wedge` reads sin θ = 1.0 with arm 9.9999999e-9. The
  faces cross square, and the arm the angle is metered across is the
  chord's half-span `δ`, read in band. That is a band-edge reading like
  the rim's placement, not a tangency. The certification refusal is the
  established shape for it, so the row accepts it beside `Containment`
  (`chord_arm_refused`). That arm is not reached while the row is
  pinned: its cell, direct (B, A), comes after the pinned stop at
  direct (A, B). (The second question was whether it should reach the
  Boolean as a typed escalation. It reaches it as the join's
  certification refusal, the shape about fifty sweep rows accept.
  Typing every arm refusal as a Boolean decision is a wider change than
  this row, filed as HONEJOIN's
  `an-arm-refusal-at-a-chords-mint-reaches-the-boolean-as-the-joins-certification-not-a-decision`.)
  The row stays held,
  on a later stop that is not 7354's: `TiedVertexUnread … Narrow(Zero)`
  at direct (A, B), ∪, item 3 of
  `work/green/main-red-three-sweep-slow-rows-no-open-row-holds-at-7e8131eb`.
  That item now also carries the δ = 1e-6 cells found red behind the
  stop.
- **boss_union's section: right.** The dumps differ in the rim's three
  arcs on the top plane (the 7 × 11 surface pair) and nowhere else.
  Every vertex, face, edge and description reads as before. One arc,
  `18v5`, `[2π/3, 4π/3]`, is re-seated a whole turn lower to
  `[-4π/3, -2π/3]`, the same points, so the three arcs now run on one
  unbroken span. Its neighbour `20v5`, whose start at `−2π/3` it now
  shares, moved one ulp at `f64` in its start and its extent, and the
  two arcs' largest residual rose from 1.39e-16 to 4.44e-16. At
  `Interval` every moved enclosure sits inside the one it had (the seam
  end from ±2.0e-14 to ±1.3e-15) but two, both at that junction:
  `20v5`'s start widened an ulp each side, from
  `[-2.0943951023932037, -2.0943951023931877]` to
  `[-2.0943951023932046, -2.094395102393187]`, which is now `18v5`'s
  end enclosure exactly; and `18v5`'s start, shifted by `−2π`, widened
  from 1.865e-14 to 1.954e-14, one ulp at its new magnitude (8.9e-16 at
  4.19 against 4.4e-16 at 2.09). Those are the re-seating's own
  rounding, not a looser reading, so the move stays judged right; the
  first pass's "each enclosure inside the one it had" was wrong for
  these two. The `seat7` digest pin and the `m10_p_fence` `Interval` pin no
  longer cite this row. Each still holds other rows' moves (onecopy,
  germ 8072, boxfinish 9108; GREEN's `main-red-the-interval-corpus-moved-after-6fac834e-with-f64-unmoved`),
  so their values stay. The revalue row's part is below.
- **The revalue row's part: right.** `revalue_boss_union_apart_to_its_parting`
  read `(2360, 3857)` at `5ea1ac0a70` and `(2390, 3856)` at `4a94f7109b`
  (per-predicate tallies printed on runs 49998178889 and 49998183252).
  The 30 added decisions before the parting are the region-read section:
  `pc_axis_plane_parallel` +1 and `pc_rim_alignment` +1 for the pose;
  `period_near_mark` +14, `azimuth_near_cut_side` +6 and
  `curve_carrier_gap` +6 for the carried lane seating its sites on the
  rim; and 2 unnamed. Nothing flipped, nothing was laundered, and the
  parting predicate did not change. The unnamed pair is
  `pair_section::cylinders::placement`, called from
  `conic_pairs::plane_cylinder`'s `loop_of` (a backtrace taken at
  `sym::revalue::note`, run 50004471692). It is a raw `sign_within`
  under `NO-DECISION` that drops a loop only where the loop reads
  definitely outside the region, which `raw-sign-within.sh` counts. It
  is still on main: the head reads 2 unnamed of 2626. Two counts
  moved that the tallies do not break down, and they are unexplained:
  `moved` (decisions whose margin moved and re-valued) rose from 1463
  to 1474, and the checks paired fell from 3857 to 3856. The per-predicate
  tallies count decisions seen, not which moved or paired, so they
  cannot say which decisions account for either. The pin's later
  re-cuts carry their own reasons in the row's doc.

## Closed

All five moves are judged in PR 9526, and none of the pins and holds
cite this row any longer. Residue lives elsewhere:
- the near-node row's later stops, at δ = 1e-8 and 1e-6, are item 3 of
  `work/green/main-red-three-sweep-slow-rows-no-open-row-holds-at-7e8131eb`;
- the `MEET` lever on `pc_axis_plane_parallel` is
  `work/honejoin/the-germ-frames-in-band-angle-rungs-offer-a-proximity-lever`;
- typing an arm refusal as a Boolean decision is
  `work/honejoin/an-arm-refusal-at-a-chords-mint-reaches-the-boolean-as-the-joins-certification-not-a-decision`;
- the cone's axis-normal circle, a stood-in circle the reader does not
  list, is
  `work/sectcone/a-site-in-band-of-a-cones-axis-normal-circle-is-not-read-as-square-to-the-axis`
  (plane × torus's is `sectcone/plane-torus-on-the-value`'s);
- the off-row stops the review's probe met on these poses are evidence
  on `work/splice/a-near-square-rod-minus-a-box-refuses-its-departure-in-band-since-8579`
  (the square box at `20ε`, `curve_face_departure`) and
  `work/pcert/a-ruling-read-in-band-meets-consumers-that-read-no-projected-image`
  (the slab at `1e-12`, `props_meridian_axial`).
