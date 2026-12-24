---
id: main-red-closure-yml-is-red-after-pr-10390-merged
kind: issue
title: main red: closure.yml is red after PR 10390 merged
status: closed
opened: 2026-12-24
closed: 2026-12-24
priority: P1
---


`closure.yml` went red on PR 10390 after it merged (https://github.com/evgunter/cad/actions/runs/51511621009). That
run tests the dependent closure less the crates the PR seeds, outside
`gate ok`, so the gate was green when the PR merged.

A step other than the test run is red (build, wrapper check, doc-tests or classification); read the run.

Done when: each is green on main, or pinned on a row that owns it, and
the cause is traced to PR 10390 or to a merge beside it.

## Closed (2026-12-24)

Not PR 10390's. The viewer's tests did not compile: PR 10359 deleted
`common::same_document` while another PR merged beside it added a call in
`crates/viewer/tests/edit_maintenance.rs`. PR 10394 moved that call to
`Doc::bit_eq`.
