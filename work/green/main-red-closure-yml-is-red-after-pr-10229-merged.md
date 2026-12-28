---
id: main-red-closure-yml-is-red-after-pr-10229-merged
kind: issue
title: main red: closure.yml is red after PR 10229 merged
status: closed
opened: 2026-12-24
priority: P1
closed: 2026-12-25
---


`closure.yml` went red on PR 10229 after it merged (https://github.com/evgunter/cad/actions/runs/51527587719). That
run tests the dependent closure less the crates the PR seeds, outside
`gate ok`, so the gate was green when the PR merged.

A step other than the test run is red (build, wrapper check, doc-tests or classification); read the run.

Done when: each is green on main, or pinned on a row that owns it, and
the cause is traced to PR 10229 or to a merge beside it.

## Closed (2026-12-25): settled on main

The run built PR 10229's head (`30d8f4f5d9`), whose viewer tests still called `common::same_document`, a helper main had dropped. Main's merge (`c572201695a`) did not carry that call: UX's PR 10394 (`e1c07b75662`) had moved the tests to `bit_eq` before PR 10229 merged. Main built. (GREEN, lane A.)
