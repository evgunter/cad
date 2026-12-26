---
id: main-red-closure-yml-is-red-after-pr-11474-merged
kind: issue
title: main red: closure.yml is red after PR 11474 merged
status: open
opened: 2026-12-26
priority: P1
---


`closure.yml` went red on PR 11474 after it merged (https://github.com/evgunter/cad/actions/runs/51930201788). That
run tests the dependent closure less the crates the PR seeds, outside
`gate ok`, so the gate was green when the PR merged.

A step other than the test run is red (build, wrapper check, doc-tests or classification); read the run.

Done when: each is green on main, or pinned on a row that owns it, and
the cause is traced to PR 11474 or to a merge beside it.
