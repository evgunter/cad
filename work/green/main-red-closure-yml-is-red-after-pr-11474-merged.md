---
id: main-red-closure-yml-is-red-after-pr-11474-merged
kind: issue
title: main red: closure.yml is red after PR 11474 merged
status: closed
opened: 2026-12-26
priority: P1
closed: 2026-12-26
---


`closure.yml` went red on PR 11474 after it merged (https://github.com/evgunter/cad/actions/runs/51930201788). That
run tests the dependent closure less the crates the PR seeds, outside
`gate ok`, so the gate was green when the PR merged.

A step other than the test run is red (build, wrapper check, doc-tests or classification); read the run.

Done when: each is green on main, or pinned on a row that owns it, and
the cause is traced to PR 11474 or to a merge beside it.

## Closed (GREEN, lane B, round 10)

The red step was the build: `step-import`'s `adopt.rs:363` named `StepImportError::Adoption`'s field `attempts`, which EXPORT's PR 11428 (`59b5f4aa75e`, 01:13 PT) had renamed to `attempt`. IMPORTGATE's PR 10552 (`f6c0add3cbf`, 01:45 PT), written before that rename, merged with no conflict and broke the build for every closure run after it: those of PRs 10552, 11472, 11473, 11474 and 11482 all stop on that one error. IMPORTGATE's PR 11486 (`375d56e15fa`, 01:53 PT, "step-import: main compiles again") settled it on main. Closure runs since build and pass (for example 51960323673, which builds `step-import` itself). Nothing here traces to this row's PR beyond that it merged inside the window.
