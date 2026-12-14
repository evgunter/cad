---
id: a-census-run-at-a-door-moves-a-nodes-verdict-log-diagnoses-and-witness-replay-parity
kind: issue
title: A census run at a door enters a node's verdict log, where its predicates have no recourse words and the witness's and the replay's vectors part
status: open
opened: 2026-12-07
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
