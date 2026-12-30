---
id: main-red-closure-yml-is-red-after-pr-12328-merged
kind: issue
title: main red: closure.yml is red after PR 12328 merged (geom-brep the_level_tilt_reads_the_nearer_span_from_above)
status: closed
opened: 2026-12-30
closed: 2026-12-30
pr: 12347
priority: P1
---


`closure.yml` went red on PR 12328 after it merged (https://github.com/evgunter/cad/actions/runs/52640936019). That
run tests the dependent closure less the crates the PR seeds, outside
`gate ok`, so the gate was green when the PR merged.

Failing tests:

- `geom-brep curve_pair::lever_rows::the_level_tilt_reads_the_nearer_span_from_above`
- `topo star::departure::tests::a_curved_bound_is_levered_at_its_reach_from_the_vertex`

Done when: each is green on main, or pinned on a row that owns it, and
the cause is traced to PR 12328 or to a merge beside it.
