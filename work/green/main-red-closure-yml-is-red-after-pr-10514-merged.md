---
id: main-red-closure-yml-is-red-after-pr-10514-merged
kind: issue
title: main red: closure.yml is red after PR 10514 merged (editor-core::all a_canceled_search_leaves_no_refusal_without_its_size)
status: closed
opened: 2026-12-24
priority: P1
closed: 2026-12-24
pr: 10587
branch: canal/cancel-row-side
---


`closure.yml` went red on PR 10514 after it merged (https://github.com/evgunter/cad/actions/runs/51556401030). That
run tests the dependent closure less the crates the PR seeds, outside
`gate ok`, so the gate was green when the PR merged.

Failing tests:

- `editor-core::all a_blends_remedy_is_one_that_works::a_canceled_search_leaves_no_refusal_without_its_size`

Done when: each is green on main, or pinned on a row that owns it, and
the cause is traced to PR 10514 or to a merge beside it.

Closed by PR 10587: the row took its two edges by the order of their names and
expected the size for one side of the plate. It reads the side now. The row
landed with PR 10309, four minutes before PR 10514; which merge moved the
order of the names was not bisected.
