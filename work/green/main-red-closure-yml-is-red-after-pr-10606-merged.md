---
id: main-red-closure-yml-is-red-after-pr-10606-merged
kind: issue
title: main red: closure.yml is red after PR 10606 merged
status: closed
opened: 2026-12-25
priority: P1
closed: 2026-12-25
---


`closure.yml` went red on PR 10606 after it merged (https://github.com/evgunter/cad/actions/runs/51699197168). That
run tests the dependent closure less the crates the PR seeds, outside
`gate ok`, so the gate was green when the PR merged.

A step other than the test run is red (build, wrapper check, doc-tests or classification); read the run.

Done when: each is green on main, or pinned on a row that owns it, and
the cause is traced to PR 10606 or to a merge beside it.

## Closed (2026-12-25): settled on main

The run built PR 10606's head (`383514a897`), whose viewer test passed `super::placed` a bare `Step` where it takes `(Step, ReadAs)` (`sketch.rs:5511`). Main's merge (`e6ca880d3d7`) has the tuple: UX's PR 10915 (`2dc7f1b1fd1`) brought the tests to that signature before PR 10606 merged. Main built. (GREEN, lane A.)
