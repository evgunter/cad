---
id: main-red-closure-yml-is-red-after-pr-10945-merged
kind: issue
title: main red: closure.yml is red after PR 10945 merged
status: closed
opened: 2026-12-25
priority: P1
closed: 2026-12-25
---


`closure.yml` went red on PR 10945 after it merged (https://github.com/evgunter/cad/actions/runs/51709134200). That
run tests the dependent closure less the crates the PR seeds, outside
`gate ok`, so the gate was green when the PR merged.

A step other than the test run is red (build, wrapper check, doc-tests or classification); read the run.

Done when: each is green on main, or pinned on a row that owns it, and
the cause is traced to PR 10945 or to a merge beside it.

## Closed

No test had run: nextest did not parse the `default-filter` of
`.config/nextest.toml` that PR 10939 had broken (exit 96), and PR 10947
mended it. The runs on main since are in
`main-red-closure-yml-is-red-after-pr-10798-merged`.
