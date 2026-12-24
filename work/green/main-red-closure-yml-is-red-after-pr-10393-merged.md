---
id: main-red-closure-yml-is-red-after-pr-10393-merged
kind: issue
title: main red: closure.yml is red after PR 10393 merged
status: closed
opened: 2026-12-24
priority: P1
closed: 2026-12-24
---


`closure.yml` went red on PR 10393 after it merged (https://github.com/evgunter/cad/actions/runs/51512303848). That
run tests the dependent closure less the crates the PR seeds, outside
`gate ok`, so the gate was green when the PR merged.

A step other than the test run is red (build, wrapper check, doc-tests or classification); read the run.

Done when: each is green on main, or pinned on a row that owns it, and
the cause is traced to PR 10393 or to a merge beside it.

## Closed (2026-12-24)

The red step is the build: `crates/viewer/tests/edit_maintenance.rs:1243`
called `common::same_document`, whose helper had gone. This was a merge
beside PR 10393, not PR 10393 itself. UX's PR 10394
(`ux/main-red-same-document`, commit `d4ec127d5a`) compares by `bit_eq`
instead, and main builds the viewer tests again.
