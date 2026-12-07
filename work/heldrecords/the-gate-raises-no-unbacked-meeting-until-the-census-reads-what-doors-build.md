---
id: the-gate-raises-no-unbacked-meeting-until-the-census-reads-what-doors-build
kind: issue
title: Flip the gate: finish raises a meeting no record backs (plan step 5); measured early, 55 fast-set rows refuse and they are valid shapes
status: open
opened: 2026-11-18
priority: P1
cost: M
---


`plan.md`'s step 5, as a row, with the measurement `embed/records`
took when it built the type
(`a-finished-body-holds-its-contact-records-at-every-door`, 2026-11-18).

## Where the code stands

A finished body holds its records and `finish` is its one constructor.
The gate confirms every record it is handed and nothing else: it runs
the census's confirmation direction over those records
(`census::confirm_only`, called from `AtRestBody::validate` in
`crates/topo/src/validate.rs`): a record the census read and did not
confirm refuses at that door, and one no lane reads is held on its
citation with the body at `Bar::Tier3`. It searches for no meeting, so
it raises none that no record backs, and with no record it reads
nothing.

## Measured: the gate flipped early

One box, CI's build, the `ci` profile at default ε, 17,185 tests.

- Every finish running the whole of tier 3′: 170 rows refuse. 35 are
  valid disjoint curved unions at the Boolean's gate
  (`CensusUndecidable { MayOverlap }`), 41 are fixtures that finish a
  hand-built multi-solid body bare.
- Every finish confirming its records and refusing an unbacked meeting
  inside one solid (between two result solids unasked): 55 rows
  refuse, +12% wall, +14% test time, the census 6,835 → 59,672 calls.
  By cause:
  - plain extrudes and a loft the census has no lane to read
    (`contact_edge_must_carry`'s fixture profile and five probes,
    `CensusUnsupported … MeetUnread(Unsettled(Meter
    "curve_pair_pose_basin"))`; `a_lofts_chart_ends_read_as_placed`;
    `review_blend_k_rk_probes` ×2, `CensusEscalated` in band;
    `bool5r1`'s lune);
  - a fillet its own recourse says builds
    (`blend_recourse_followability::the_turn_recourse_builds_at_each_end_it_names`,
    `contact_edge_must_carry::the_contact_recourse_is_followable_at_each_site_kind`);
  - the split's own unrecorded touches (`split_pinch_keeps` ×5,
    `a_keel_wrapped_at_both_ends_splits_as_a_ring`,
    `a_vertex_on_a_grazing_plane` in band);
  - Boolean rows: `three_solids_on_one_line::the_plate_joins_an_edge_lying_in_a_face_as_one_body`,
    `face_face_touch` ×2 (the bridged rods' unrecorded tangent line),
    `sliver_shell_role` (its typed `Escalated` becomes
    `ResultInvalid[CensusEscalated]`), `near_tangent_pierce_poses`
    (2 of 6 unions), `join_pierce_runs_sweep`;
  - four hand-built fixtures that touch themselves, finished bare;
  - the census's decisions entering every node's verdict log: six
    editor-core rows diagnose `PredicateFlip pm_census_ef_residual`
    where they diagnosed `GroupResized` or `Upstream`
    (`resolve_piece_ladder` ×2, `resolve_upstream_scope` ×2,
    `edit_ruled_carve`, `edit_refusal_recourse`), and the census's
    predicates have no words in the recourse table.
- The slow set and the 1e-6 and 1e-12 rows were not measured.

## Owed before the flip

The census's lanes (`work/atrest/`'s curved edge–edge count,
`work/reachhold/census-cross-solid-curved-pairs-undecidable-on-shell-results.md`,
this program's rows on the split's own touches), words for the census's
predicates where a node's verdict log reads them, and a re-measurement
at three ε with the slow set.

The flip itself is `AtRestBody::validate` running the whole census
(`census::census_and_certify`) where it runs `census::confirm_only`
today, and refusing on every finding.

**`finish(Built::of(Body::clone(&finished)))` drops true records,
silently** (PR 7124's reviews, 2026-11-23). A finished body's clone
handed back to the gate bare finishes with no record though the body
it was cloned from held some, and the result reads `Bar::Tier3` like
any body with none
(`topo review_7124_delta_probes::probe_d3_ways_round`: a corner kiss's
clone, one record held, none after). Nothing refuses it because no
gate searches a body for a meeting its records do not state, which is
this row; when the gate is flipped, that call refuses
`UnrecordedContact`, and until then it rests on every door spelling
what it hands (`Built::of` is greppable) and on the mutants in PR
7124's body.

## 2026-12-06 — a dropped record passes the Boolean's gate (PR 8487's review)

PR 8487's reviewer showed, under a mutant that drops every record `part_riders`' re-read lands, a Boolean result missing three real contact records (a vertex on the top at the lying end, the lying edge in the top, an apex resting on the top away from the slit) passing `boolean::ops::gate` and returning `BooleanResult::Body`; only tier 3′ (`validate_pseudomanifold`) reported them `UnrecordedContact`. README tier 3 (iii): such a contact inside one op's result is that op's defect, refused typed. This is the flip's population, not a new class: until the gate raises an unbacked meeting, a carry that drops a record is caught only by a row that asserts 3′. Probe: `heldrecords/review-zip-stale-dbec14` @ `71f05b9b7`, mutant M5.

## 2026-12-06 — an operand finished again with no record carries none (PR 8483's review)

PR 8483's reviewer showed, the same on main as on that branch: a body
that holds records, finished again holding none
(`topo::finish(Built::of(body.into_body()))`), reads `Bar::Tier3`, and
`subtract(stripped, plate)` then builds at bar `Tier3Prime` while
`validate_pseudomanifold` on the result reads `UnrecordedContact` for
the contact the stripped operand no longer records. A result's bar
ignores its operands' bars: the op's gate confirms the records it is
handed and searches for no meeting they do not state. Same population
as the section above. Probes: `heldrecords/review-records-on-operand-4577bf`
@ `c6b1973d1`.

## 2026-12-07 — the split's census is scoped to what the split made

The split's census reads only what the split made. Ev's PR 7068
decision 3 (`work/bypiece/an-op-over-an-assembly-answers-only-for-what-it-made.md`)
rules that an op over an assembly answers only for what it made: cells
carried unchanged between two pieces keep their meeting unread. So
the split's door runs its census over the cells the split made against
the rest, as a `⊔`'s gate censuses only between its arrivals
(`AtRestBody::validate_assembled`). It does not run a search over each
whole side. A whole-side search re-raises the assembly's own overlap on
the split's side. Measured 2026-12-07 (`heldrecords/split-3prime-gate-measure`,
every ε): editor-core `ops_over_an_overlapping_assemble`
`a_split_of_the_crossed_bars_keeps_each_bars_pieces_and_the_one_finding`,
`a_split_of_a_tee_whose_end_lies_inside_its_neighbour_refuses_today`
and `a_whole_body_boolean_of_a_side_holding_both_crossed_bars_refuses`
refuse `InstanceInterference`, `SameSideInterference` and
`UnrecordedContact { EdgeFacePierce }` between the two bars.

## 2026-12-07 — blockers before the flip at the split's door

Measured by `heldrecords/split-3prime-gate` (that row's 2026-12-07
section has the slate).
Each is open, banded P1 or above (a blocker takes the band of the row
that waits on it):

- the operand fixture that touches itself and is finished bare:
  `the-figure-eight-plate-fixture-touches-itself-along-its-pinch-and-is-finished-with-no-record`;
- the vertex-on-face record for a one-run ON vertex inside a section
  face (cause B's residue):
  `a-split-leaves-an-on-vertex-of-one-run-touching-its-section-face-unrecorded`;
- the curved pinch's two closed circles, recorded:
  `a-splits-curved-pinch-along-a-closed-keel-records-no-edge-edge-pair`;
- E, curved faces of two solids within reach:
  `work/reachhold/census-cross-solid-curved-pairs-undecidable-on-shell-results.md`;
- C, a curved edge pair on ordinary curved sections as well as slivers:
  `work/atrest/the-census-cannot-settle-a-curved-edge-edge-count-on-a-splits-sliver-sides.md`;
- D, an in-band escalation typed as an escalation:
  `a-split-side-whose-census-escalates-in-band-refuses-as-not-at-rest`;
- the verdict log's class:
  `a-census-run-at-a-door-moves-a-nodes-verdict-log-diagnoses-and-witness-replay-parity`.
