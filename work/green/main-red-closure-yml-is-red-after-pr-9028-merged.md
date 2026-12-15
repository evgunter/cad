---
id: main-red-closure-yml-is-red-after-pr-9028-merged
kind: issue
title: main red: closure.yml is red after PR 9028 merged (pncad::all the_north_star_audit_has_a_row_for_every_tour_stop)
status: open
opened: 2026-12-12
priority: P1
---


`closure.yml` went red on PR 9028 after it merged (https://github.com/evgunter/cad/actions/runs/48947931450). That
run tests the dependent closure less the crates the PR seeds, outside
`gate ok`, so the gate was green when the PR merged.

Failing tests:

- `pncad::all the_north_star_audit_has_a_row_for_every_tour_stop`

Done when: each is green on main, or pinned on a row that owns it, and
the cause is traced to PR 9028 or to a merge beside it.
