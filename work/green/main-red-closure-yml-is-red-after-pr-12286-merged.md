---
id: main-red-closure-yml-is-red-after-pr-12286-merged
kind: issue
title: main red: closure.yml is red after PR 12286 merged (editor-core left_out_of_the_record_refuse)
status: closed
opened: 2026-12-29
closed: 2026-12-31
pr: 12237
priority: P1
---


`closure.yml` went red on PR 12286 after it merged (https://github.com/evgunter/cad/actions/runs/52606835744). That
run tests the dependent closure less the crates the PR seeds, outside
`gate ok`, so the gate was green when the PR merged.

Failing tests:

- `editor-core names::emit_topo::a_fused_tools_losses::left_out_of_the_record_refuse`

A step other than the test run is red (build, wrapper check, doc-tests or classification); read the run.

Done when: each is green on main, or pinned on a row that owns it, and
the cause is traced to PR 12286 or to a merge beside it.

## Settled (2026-12-31, GREEN lane A)

Not PR 12286: the test was red on main from two merges that were each green alone,
BORDERS's PR 11337 (an edge a cut's fusing made refuses) and PR 12246 (faces are named
last), and BORDERS's PR 12237 (`b3ef363b04e`) cured it, as the closed
`work/green/main-red-closure-yml-is-red-after-pr-12275-merged.md` says. The test passes
on main `591c24ea531`, run alone.

