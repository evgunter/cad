---
id: the-censuss-decisions-enter-node-verdict-logs-and-have-no-recourse-words
kind: issue
title: Under the flipped gate the census's decisions enter every node's verdict log and digest, and its predicates have no words in the recourse table
status: open
opened: 2026-12-07
priority: P2
cost: M
---

Found by the gate-flip re-measurement (`heldrecords/gate-flip-measure`, 2026-12-07; the flip and its variants are in `the-gate-raises-no-unbacked-meeting-until-the-census-reads-what-doors-build.md`).

## What

The flipped gate's census runs at every finish, so its decisions land
in each node's verdict log and digest, and a refusal names a census
predicate the recourse table has no words for. Rows that move under
variant (ii) for that reason, not for a refusal of the body:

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

The 2026-11-18 measurement named the first two kinds; the leaf rows are
new with the 1e-6 measurement.

## Owed

Words for the census's predicates in the recourse table, and a ruling
on whether a finish's census decisions belong in a node's verdict log
(the leaf protocol compares them) or are held off it as a sweep leaf's
finish record is.
