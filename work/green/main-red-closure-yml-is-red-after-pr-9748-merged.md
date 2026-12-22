---
id: main-red-closure-yml-is-red-after-pr-9748-merged
kind: issue
title: main red: closure.yml is red after PR 9748 merged (pncad::all the_north_star_audit_has_a_row_for_every_tour_stop)
status: closed
opened: 2026-12-22
priority: P1
closed: 2026-12-22
branch: pydoor/bench-stops-resolve
pr: 9755
---


`closure.yml` went red on PR 9748 after it merged (https://github.com/evgunter/cad/actions/runs/51000560295). That
run tests the dependent closure less the crates the PR seeds, outside
`gate ok`, so the gate was green when the PR merged.

Failing tests:

- `pncad::all the_north_star_audit_has_a_row_for_every_tour_stop`

Done when: each is green on main, or pinned on a row that owns it, and
the cause is traced to PR 9748 or to a merge beside it.

## Closed

Closed 2026-12-22 by PYDOOR's cross-program sitting. The cause is PR
9740, not PR 9748: 9740 moved the bench stops' names into a table of
`(angle, name)` pairs (`demos/tour/src/assembly.rs` `SWINGS`), where the
north-star audit's roster scan cannot read them, so the audit missed
`bench`, `bench60` and `bench90`. PR 9755 builds each entry through a
`const fn bench_swing(name, degrees)` whose first argument is the stop's
name as a literal, which the scan resolves.
