---
id: main-red-closure-yml-is-red-after-pr-11449-merged
kind: issue
title: main red: closure.yml is red after PR 11449 merged (viewer the_editors_reading_and_words_of_each_entity)
status: open
opened: 2026-12-26
priority: P1
---


`closure.yml` went red on PR 11449 after it merged (https://github.com/evgunter/cad/actions/runs/51929296926). That
run tests the dependent closure less the crates the PR seeds, outside
`gate ok`, so the gate was green when the PR merged.

Failing tests:

- `viewer placement::side_tests::kind_changes::the_editors_reading_and_words_of_each_entity`

Done when: each is green on main, or pinned on a row that owns it, and
the cause is traced to PR 11449 or to a merge beside it.
