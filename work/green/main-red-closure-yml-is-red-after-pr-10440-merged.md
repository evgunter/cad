---
id: main-red-closure-yml-is-red-after-pr-10440-merged
kind: issue
title: main red: closure.yml is red after PR 10440 merged (editor-core::all a_canceled_search_leaves_no_refusal_without_its_size)
status: closed
opened: 2026-12-24
priority: P1
closed: 2026-12-25
---


`closure.yml` went red on PR 10440 after it merged (https://github.com/evgunter/cad/actions/runs/51575373056). That
run tests the dependent closure less the crates the PR seeds, outside
`gate ok`, so the gate was green when the PR merged.

Failing tests:

- `editor-core::all a_blends_remedy_is_one_that_works::a_canceled_search_leaves_no_refusal_without_its_size`

Done when: each is green on main, or pinned on a row that owns it, and
the cause is traced to PR 10440 or to a merge beside it.

## Closed (2026-12-25): settled on main

The red was main's, not PR 10440's: `a_canceled_search_leaves_no_refusal_without_its_size` read 39.9 mm where it held 24.9 mm on every run since it landed (PR 10309), because which side the first two edges share goes by the order of their names. It is red at PR 10440's merge (`7c3992e1f5c`, run locally). CANAL's PR 10587 (`ded4864b586`) has the row read the side from a run nobody cancels, as its sibling row does, and it passes on main `24bc50b194e`. (GREEN, lane A.)
