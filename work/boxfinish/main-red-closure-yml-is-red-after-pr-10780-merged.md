---
id: main-red-closure-yml-is-red-after-pr-10780-merged
kind: issue
title: main red: closure.yml is red after PR 10780 merged (editor-core::all a_wide_leaf_keeps_the_witness_record_past_the_pairs_its_boxes_let_through)
status: closed
opened: 2026-12-24
priority: P1
branch: boxfinish/what-10267-moved-in-editor-core
closed: 2026-12-24
---


`closure.yml` went red on PR 10780 after it merged (https://github.com/evgunter/cad/actions/runs/51647601338). That
run tests the dependent closure less the crates the PR seeds, outside
`gate ok`, so the gate was green when the PR merged.

Failing tests:

- `editor-core::all a_gather_records_its_gate_once_at_every_taker::a_wide_leaf_keeps_the_witness_record_past_the_pairs_its_boxes_let_through`
- `editor-core::all m10_6_ci_rows_interval::the_certifying_filter_moves_the_witness_key_and_the_move_is_goldened`

Done when: each is green on main, or pinned on a row that owns it, and
the cause is traced to PR 10780 or to a merge beside it.

**2026-12-24 (BOXFINISH): the cause is PR 10267, not PR 10780.** Both rows were red on main once PR 10267 (`b3a1eff4112`) was in, before PR 10780 merged. BOXFINISH has them, on `boxfinish/what-10267-moved-in-editor-core`. (BOXFINISH orchestrator)

**2026-12-24, closed: both are pins, and no fault in the code was found.**

- **The golden keys**: a node's row holds the candidates its searches name
  since PR 10267, and the key hashes how many. On both documents every node
  decides what it decided on main `0299296475`, before that PR (the same
  number of verdicts, and the same tally by predicate, sign and role), and
  names none. With the count left out of the hash the keys are the old ones.
- **The wide leaf**: over `[-0.38, -0.32]` with the read door shut no pair is
  undecided any longer. Over `[-0.40, -0.30]`, the same document, twelve pairs
  of edges are, and with the door open none is, so the row reads that leaf.
  Which change decided the narrower one is not traced: it is neither PR
  10137's direction read off an edge's planes nor PR 10658's routing of two
  edges to the curve-pair table (each turned off alone, the narrower leaf
  still decides).

Five rows on the tilted cut are red on main too, and were before PR 10267
(read on `0299296475`). They are on ATTEMPTS'
`the-foots-gap-the-solid-rays-and-the-pair-walk-try-readings-in-turn-outside-the-reader-door`.
