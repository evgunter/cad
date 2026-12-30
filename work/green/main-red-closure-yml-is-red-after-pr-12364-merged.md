---
id: main-red-closure-yml-is-red-after-pr-12364-merged
kind: issue
title: main red: closure.yml is red after PR 12364 merged (topo::all a_removed_member_settles_what_a_kept_piece_leaves_unread)
status: closed
opened: 2026-12-30
closed: 2026-12-30
priority: P1
---


`closure.yml` went red on PR 12364 after it merged (https://github.com/evgunter/cad/actions/runs/52678536614). That
run tests the dependent closure less the crates the PR seeds, outside
`gate ok`, so the gate was green when the PR merged.

Failing tests:

- `topo::all vertex_on_edge_records::a_removed_member_settles_what_a_kept_piece_leaves_unread`

Done when: each is green on main, or pinned on a row that owns it, and
the cause is traced to PR 12364 or to a merge beside it.

## Closed (2026-12-30)

Green again since PR 12374 (`433102e3e05`), which gives the row a pose that is
still in band. The cause is PR 12236 (`c65e4f67ab7`) or PR 12369, which holds
the tracker alone, and not PR 12364. The row by itself, dev build, ε 1e-9:

| main at | the row |
|---|---|
| `a7eb8623d16`, before both | passes |
| `153ed07ef83`, with both and before PR 12364 | red |
| `b8e9f0c2d42`, with PR 12364 | red |
