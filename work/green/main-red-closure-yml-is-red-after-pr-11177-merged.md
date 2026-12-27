---
id: main-red-closure-yml-is-red-after-pr-11177-merged
kind: issue
title: main red: closure.yml is red after PR 11177 merged
status: closed
opened: 2026-12-26
priority: P1
closed: 2026-12-26
pr: 11755
---


`closure.yml` went red on PR 11177 after it merged (https://github.com/evgunter/cad/actions/runs/52021259701). That
run tests the dependent closure less the crates the PR seeds, outside
`gate ok`, so the gate was green when the PR merged.

A step other than the test run is red (build, wrapper check, doc-tests or classification); read the run.

Done when: each is green on main, or pinned on a row that owns it, and
the cause is traced to PR 11177 or to a merge beside it.

## Closed

The build. PR 11713 removed `UnitVec3::squared`, and PR 11177, merged beside
it, still called it at two places in `topo`. PR 11755 names
`UnitVec3::along` there.
