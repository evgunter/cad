---
id: main-red-closure-yml-is-red-after-pr-10780-merged
kind: issue
title: main red: closure.yml is red after PR 10780 merged (editor-core::all a_wide_leaf_keeps_the_witness_record_past_the_pairs_its_boxes_let_through)
status: dispatched
opened: 2026-12-24
priority: P1
branch: boxfinish/what-10267-moved-in-editor-core
---


`closure.yml` went red on PR 10780 after it merged (https://github.com/evgunter/cad/actions/runs/51647601338). That
run tests the dependent closure less the crates the PR seeds, outside
`gate ok`, so the gate was green when the PR merged.

Failing tests:

- `editor-core::all a_gather_records_its_gate_once_at_every_taker::a_wide_leaf_keeps_the_witness_record_past_the_pairs_its_boxes_let_through`
- `editor-core::all m10_6_ci_rows_interval::the_certifying_filter_moves_the_witness_key_and_the_move_is_goldened`

Done when: each is green on main, or pinned on a row that owns it, and
the cause is traced to PR 10780 or to a merge beside it.

**2026-12-24 (BOXFINISH): the cause is PR 10267, not PR 10780.** Both rows were red on main once PR 10267 (`b3a1eff4112`) was in, before PR 10780 merged. BOXFINISH has them, on `boxfinish/what-10267-moved-in-editor-core`, with five more editor-core rows that the same PR moved; each move's cause is named before its pin changes. (BOXFINISH orchestrator)
