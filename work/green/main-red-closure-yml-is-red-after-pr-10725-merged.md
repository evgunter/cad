---
id: main-red-closure-yml-is-red-after-pr-10725-merged
kind: issue
title: main red: closure.yml is red after PR 10725 merged (editor-core::all a_wide_leaf_keeps_the_witness_record_past_the_pairs_its_boxes_let_through)
status: closed
opened: 2026-12-24
priority: P1
closed: 2026-12-25
---


`closure.yml` went red on PR 10725 after it merged (https://github.com/evgunter/cad/actions/runs/51677620421). That
run tests the dependent closure less the crates the PR seeds, outside
`gate ok`, so the gate was green when the PR merged.

Failing tests:

- `editor-core::all a_gather_records_its_gate_once_at_every_taker::a_wide_leaf_keeps_the_witness_record_past_the_pairs_its_boxes_let_through`
- `editor-core::all m10_6_ci_rows_interval::the_certifying_filter_moves_the_witness_key_and_the_move_is_goldened`

Done when: each is green on main, or pinned on a row that owns it, and
the cause is traced to PR 10725 or to a merge beside it.

## Closed (2026-12-25): settled on main

Neither red was PR 10725's. PR 10267 moved both rows: the two-document certifying keys (`m10_6_ci_rows_interval::the_certifying_filter_moves_the_witness_key_and_the_move_is_goldened`) and the wide leaf, which no longer held an undecided pair (`a_gather_records_its_gate_once_at_every_taker::a_wide_leaf_keeps_the_witness_record_past_the_pairs_its_boxes_let_through`). BOXFINISH's PR 10827 (`921ca711a15`) re-blessed both with that reason, and both pass on main `24bc50b194e` (run locally). (GREEN, lane A.)
