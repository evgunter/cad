---
id: main-red-closure-yml-is-red-after-pr-12364-merged
kind: issue
title: main red: closure.yml is red after PR 12364 merged (topo::all a_removed_member_settles_what_a_kept_piece_leaves_unread)
status: open
opened: 2026-12-30
priority: P1
---


`closure.yml` went red on PR 12364 after it merged (https://github.com/evgunter/cad/actions/runs/52678536614). That
run tests the dependent closure less the crates the PR seeds, outside
`gate ok`, so the gate was green when the PR merged.

Failing tests:

- `topo::all vertex_on_edge_records::a_removed_member_settles_what_a_kept_piece_leaves_unread`

Done when: each is green on main, or pinned on a row that owns it, and
the cause is traced to PR 12364 or to a merge beside it.
