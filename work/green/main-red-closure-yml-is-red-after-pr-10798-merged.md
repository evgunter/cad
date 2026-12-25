---
id: main-red-closure-yml-is-red-after-pr-10798-merged
kind: issue
title: main red: closure.yml is red after PR 10798 merged
status: closed
opened: 2026-12-25
priority: P1
closed: 2026-12-25
---


`closure.yml` went red on PR 10798 after it merged (https://github.com/evgunter/cad/actions/runs/51707963675). That
run tests the dependent closure less the crates the PR seeds, outside
`gate ok`, so the gate was green when the PR merged.

A step other than the test run is red (build, wrapper check, doc-tests or classification); read the run.

Done when: each is green on main, or pinned on a row that owns it, and
the cause is traced to PR 10798 or to a merge beside it.

## Closed

No test had run. The head carried a comment inside the `default-filter` of
`.config/nextest.toml`, from PR 10939, so nextest did not start (exit 96).
PR 10947 mended that. On main after it, at `bb4c14c2f`, with PRs 10798 and
10829 in, the fast tests of the closure's crates pass: 5,945 in probe run
51709662780 (`editor-core`, `step-export`, `step-import`, `pncad`, `viewer`)
and 4,640 in 51709738900 (`sweep`, `verbs`, `mesh`, `profile`, `stl`).
`pncad-py` was not run.
