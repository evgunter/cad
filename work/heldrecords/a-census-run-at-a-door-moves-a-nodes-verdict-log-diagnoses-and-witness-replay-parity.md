---
id: a-census-run-at-a-door-moves-a-nodes-verdict-log-diagnoses-and-witness-replay-parity
kind: issue
title: A census run at a door enters a node's verdict log, where its predicates have no recourse words and the witness's and the replay's vectors part
status: closed
opened: 2026-12-07
closed: 2026-12-08
pr: 8751
priority: P1
cost: M
refs: [the-gate-raises-no-unbacked-meeting-until-the-census-reads-what-doors-build, the-splits-at-rest-gate-reads-tier-3-where-a-finished-body-owes-tier-3-prime]
---

Filed by `heldrecords/split-3prime-gate` (2026-12-07). It is the
verdict-log class that the gate row's 2026-11-18 measurement names, given
a row of its own so that the flip can wait on it.

## What

When a door's finish runs the census search, the census's decisions
land in the node's verdict log. Two things move as a result.

- **Diagnoses.** The editor reads a census predicate as the node's
  diagnosis, and the recourse table has no words for it. Measured by
  `embed/records` (the gate row, 2026-11-18): six editor-core rows
  diagnose `PredicateFlip pm_census_ef_residual` where before they read
  `GroupResized` or `Upstream`. Those rows are `resolve_piece_ladder` ×2,
  `resolve_upstream_scope` ×2, `edit_ruled_carve` and
  `edit_refusal_recourse`.
- **Witness–replay parity.** Measured on `heldrecords/split-3prime-gate-measure`,
  where the split's finish runs `census::census_and_certify` (scratch
  21401b2af). At default ε, 1e-6 and 1e-12,
  `crates/editor-core/tests/witness_premises_rows.rs`
  `a_point_replay_states_the_witnesss_vector_on_curved_documents`
  stops on `vectors part on ["cut_cylinder", "cup"]`, where it is
  pinned to stop on `["cup"]`. So on `cut_cylinder` the `f64` witness's
  verdict vector and the `Interval` replay's part. Which census
  decisions part them was not traced.

## Owed

Words for the census's predicates where a verdict log reads them, and
the census's decisions logged alike at the witness and the replay (or
held off the log as the leaf's finish is). Both are needed before any
door's finish runs the census search.

## 2026-12-07 — the whole gate flipped (`heldrecords/gate-flip-measure`)

With `AtRestBody::validate` running `census::census_and_certify` at
every finish (the gate row's 2026-12-07 section, variant (ii)), 11
rows move at each ε for this class alone:

- `crates/topo/src/tier3_tests.rs`
  `tier_three_and_tier_two_record_every_decision_as_a_check` (`:4161`:
  tier 3's recorded choices now include `pm_census_ef_residual`,
  `pm_census_ee_parallel`, `pm_census_ee_span`);
- `crates/editor-core/tests/edit_refusal_recourse.rs`
  `every_predicate_a_subtract_logs_has_words_or_a_reason`
  (`pm_census_ee_span`, `pm_census_ef_residual` without words);
- `m4_pr4_ci::diagnosis_corpus_is_golden` (digest drifted),
  `m4_pr4_resolve::a_vanished_join_diagnoses_honestly_with_tombstone`,
  `resolve_piece_ladder::a_vanished_rim_piece_whose_union_parts_at_its_candidates_names_the_query`
  (diagnose `Parted` where they pinned another rung);
- `shell8_r1_probes::r1_the_roles_read_is_per_hollow_solid` (a count
  of reads, 302 → 420);
- the interval leaf rows `witness_premises_rows` ×3,
  `docm9_range::the_plates_narrow_hole_radius_leaves_certify_against_their_witness`
  (refused `budget`),
  `a_bore_taken_alone_is_smooth_at_its_seams_interval::the_pads_bore_finishes_alone_over_the_box_at_sym`:
  a leaf's verdict vector now holds the census's decisions, so a leaf
  and its witness part or the budget runs out.

The leaf rows (the parity above among them) move at every ε. Of the 2026-11-18 six, `resolve_upstream_scope` ×2 and `edit_ruled_carve`
no longer move; `resolve_piece_ladder` diagnoses `Parted` where it
pinned another rung.

## 2026-12-08 — landed (`heldrecords/census-log`, PR 8751)

**The diagnoses moved because the census's decisions were choices.**
`AtRestBody::validate` takes tier 3 under `k_stats::checking` ("it
reads a body already built, so another sign can only refuse it"), but
ran `census::confirm_only` outside it, and the flip's
`census_and_certify` beside it; a choice is what the editor's
first-turn reading takes for a turn that built something. Both gate
confirms (`validate`, `validate_assembled`'s carried records) now run
as checks; `validate_assembled`'s `record_at_rest` stays a choice, the
`⊔`'s deciding operation. Under the flip with its census a check too,
`resolve_piece_ladder`, `m4_pr4_resolve`, `diagnosis_corpus_is_golden`
and `tier3_tests`' decision record no longer move. Pin:
`topo` `tier3_tests::the_gate_confirms_a_bodys_records_as_checks`.

**The parity parted on the census's curve-pair meetings.** Every
`pm_census_*` count was equal at the witness and the replay; only
`curve_pair::meet`'s route decisions differed (on `cut_cylinder`'s
extrude leaf, `curve_pair_pose_held_one_piece` 24 against 0, three
others). The census now reads its meetings with their verdicts off
the log and, where a meeting refuses, its escalations on it, ledger row
F49 (`census/curved.rs` `meet_unlogged`,
`k_stats::unlogged_but_escalations`); its other decisions stay logged,
alike. A refusal's escalations stay because ∖ reads `curved_overlap`
with its typed errors dropped, and the driver's cue to refine is the
escalation (PR 8751's review); a decided meeting's are dropped, as
`splice_superseded` argues, since forwarding them stopped every leaf
of `a_flip_on_a_body_with_a_round_hole_is_refused_named` short of its
crossing from certifying under the flip. The route class at other `meet`
callers is filed on CPAIR's slate
(`a-curve-pair-meetings-route-decisions-differ-between-f64-and-an-enclosure-scalar`).
Pin: `topo` `census::curved::tests::the_census_reads_a_curved_meeting_off_the_log`.

**Words**: every census predicate on a logged door has words in
`topo::decision_words` (pin `topo` `census_words`).

**Under the flip, four of the eleven still move**, at default ε and
1e-12. `shell8_r1_probes::r1_the_roles_read_is_per_hollow_solid`
counts the census search's own reads, red on base and head alike: a
cost of the flip, not the log. The other three: `docm9_range::the_plates_narrow_hole_radius_leaves_certify_against_their_witness`,
`witness_premises_rows::members_of_the_plates_certified_leaf_build_as_the_witness_did`
and `the_pads_bore_finishes_alone_over_the_box_at_sym_interval`. None
is the log: each leaf's census escalates `curve_pair_pose_one_curve`
over its box (the hole's two arcs on one circle, a margin of
`[4e-18, 2.5e-9]` across the zero bound), refusing the leaf, which the
drive bisects into its budget. That is the gate row's in-band curved
class; noted there.
