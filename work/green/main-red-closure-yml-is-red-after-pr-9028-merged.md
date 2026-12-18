---
id: main-red-closure-yml-is-red-after-pr-9028-merged
kind: issue
title: main red: closure.yml is red after PR 9028 merged (pncad::all the_north_star_audit_has_a_row_for_every_tour_stop)
status: closed
opened: 2026-12-12
priority: P1
closed: 2026-12-17
---


`closure.yml` went red on PR 9028 after it merged (https://github.com/evgunter/cad/actions/runs/48947931450). That
run tests the dependent closure less the crates the PR seeds, outside
`gate ok`, so the gate was green when the PR merged.

Failing tests:

- `pncad::all the_north_star_audit_has_a_row_for_every_tour_stop`

Done when: each is green on main, or pinned on a row that owns it, and
the cause is traced to PR 9028 or to a merge beside it.

## Closed (2026-12-17): green on main

`docs/guide/north-star-audit.md` now carries the `clevis` row (52), and the
test passes in every full-suite leg of the 12-16 scheduled nightly
(49725999592), e.g. `PASS [0.023s] pncad::all
the_north_star_audit_has_a_row_for_every_tour_stop`. The fixing merge was
not bisected.
