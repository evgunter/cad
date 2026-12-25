---
id: main-red-closure-yml-is-red-after-pr-10884-merged
kind: issue
title: main red: closure.yml is red after PR 10884 merged
status: closed
opened: 2026-12-25
priority: P1
closed: 2026-12-25
---


`closure.yml` went red on PR 10884 after it merged (https://github.com/evgunter/cad/actions/runs/51713942167). That
run tests the dependent closure less the crates the PR seeds, outside
`gate ok`, so the gate was green when the PR merged.

A step other than the test run is red (build, wrapper check, doc-tests or classification); read the run.

Done when: each is green on main, or pinned on a row that owns it, and
the cause is traced to PR 10884 or to a merge beside it.

## Closed (2026-12-25): settled on main

The run read PR 10884's head (`3ed0d6cfb7`), whose `.config/nextest.toml` had two comment lines inside `profile.ci.default-filter`, which the filterset parser refuses. Main's merge (`019939a496e`) took main's filter, with the comment outside it, and every run since parses it. (GREEN, lane A.)
