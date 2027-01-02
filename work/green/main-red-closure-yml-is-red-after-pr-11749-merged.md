---
id: main-red-closure-yml-is-red-after-pr-11749-merged
kind: issue
title: main red: closure.yml is red after PR 11749 merged (editor-core a_flat_triangles_interior_hits_are_accepted)
status: closed
opened: 2026-12-26
priority: P1
closed: 2026-12-28
pr: 11976
---


`closure.yml` went red on PR 11749 after it merged (https://github.com/evgunter/cad/actions/runs/52018437954). That
run tests the dependent closure less the crates the PR seeds, outside
`gate ok`, so the gate was green when the PR merged.

Failing tests:

- `editor-core resolve::pick::tests::a_flat_triangles_interior_hits_are_accepted`

Done when: each is green on main, or pinned on a row that owns it, and
the cause is traced to PR 11749 or to a merge beside it.

## Closed 2026-12-28 (GREEN, lane C, PR 11976)

Not PR 11749's: the pick row is a counterexample search, and closure run
52018437954 drew seed `0x50a1039edb18f7b5`, on which it fails on main and on
every merge since VGEOM PR 7928 (`1ceb5a5eba6`), whose first parent passes.
The draw is pinned red at every ε as
`resolve::pick::tests::a_flat_triangles_interior_hits_are_accepted_on_a_found_seed`,
and its fix is VGEOM's
`work/vgeom/an-axis-planar-pick-reads-its-parameter-off-by-more-than-the-row-allows.md` (P2).
