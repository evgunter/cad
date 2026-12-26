---
id: main-red-closure-yml-is-red-after-pr-11749-merged
kind: issue
title: main red: closure.yml is red after PR 11749 merged (editor-core a_flat_triangles_interior_hits_are_accepted)
status: open
opened: 2026-12-26
priority: P1
---


`closure.yml` went red on PR 11749 after it merged (https://github.com/evgunter/cad/actions/runs/52018437954). That
run tests the dependent closure less the crates the PR seeds, outside
`gate ok`, so the gate was green when the PR merged.

Failing tests:

- `editor-core resolve::pick::tests::a_flat_triangles_interior_hits_are_accepted`

Done when: each is green on main, or pinned on a row that owns it, and
the cause is traced to PR 11749 or to a merge beside it.
