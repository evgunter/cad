---
id: main-red-closure-yml-is-red-after-pr-8781-merged
kind: issue
title: main red: closure.yml is red after PR 8781 merged
status: closed
opened: 2026-12-15
priority: P1
closed: 2026-12-17
---


`closure.yml` went red on PR 8781 after it merged (https://github.com/evgunter/cad/actions/runs/49413567890). That
run tests the dependent closure less the crates the PR seeds, outside
`gate ok`, so the gate was green when the PR merged.

A step other than the test run is red (build, wrapper check, doc-tests or classification); read the run.

Done when: each is green on main, or pinned on a row that owns it, and
the cause is traced to PR 8781 or to a merge beside it.

## Closed (2026-12-17): the job did not finish, so there is no red

The closure job lost its runner (GitHub's annotation: "The hosted runner
lost communication with the server", or the test step cancelled with the
outcome step skipped). No test failed and no step reported a failure. With
the outcome step unreached, `other_red` is empty, and the report step
passes `--other-red` for anything not `false`, so `scripts/closure-red.py`
filed a P1 for a run that says nothing about the PR. The reporter's fix is
`closure-red-files-a-main-red-for-a-closure-job-that-never-finished`.
