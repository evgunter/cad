---
id: main-red-closure-yml-is-red-after-pr-12275-merged
kind: issue
title: main red: closure.yml is red after PR 12275 merged (editor-core left_out_of_the_record_refuse)
status: open
opened: 2026-12-29
priority: P1
---


`closure.yml` went red on PR 12275 after it merged (https://github.com/evgunter/cad/actions/runs/52595388759). That
run tests the dependent closure less the crates the PR seeds, outside
`gate ok`, so the gate was green when the PR merged.

Failing tests:

- `editor-core names::emit_topo::a_fused_tools_losses::left_out_of_the_record_refuse`

Done when: each is green on main, or pinned on a row that owns it, and
the cause is traced to PR 12275 or to a merge beside it.
