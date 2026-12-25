---
id: main-red-closure-yml-is-red-after-pr-10914-merged
kind: issue
title: main red: closure.yml is red after PR 10914 merged
status: closed
opened: 2026-12-25
priority: P1
closed: 2026-12-25
---


`closure.yml` went red on PR 10914 after it merged (https://github.com/evgunter/cad/actions/runs/51700157044). That
run tests the dependent closure less the crates the PR seeds, outside
`gate ok`, so the gate was green when the PR merged.

A step other than the test run is red (build, wrapper check, doc-tests or classification); read the run.

Done when: each is green on main, or pinned on a row that owns it, and
the cause is traced to PR 10914 or to a merge beside it.

**Closed.** The red was main's and not PR 10914's: the viewer's own tests did
not compile (`crates/viewer/src/sketch.rs:5511`, a fresh arc placed without its
`ReadAs`), from PR 10516 landing beside a new row. PR 10915 mended it at 01:18
UTC. No test of the closure ran in that job, so it says nothing else.
