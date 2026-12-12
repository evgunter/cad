---
id: main-red-closure-yml-is-red-after-pr-8539-merged
kind: issue
title: main red: closure.yml is red after PR 8539 merged
status: closed
opened: 2026-12-06
priority: P1
closed: 2026-12-09
---


`closure.yml` went red on PR 8539 after it merged (https://github.com/evgunter/cad/actions/runs/47652399230). That
run tests the dependent closure less the crates the PR seeds, outside
`gate ok`, so the gate was green when the PR merged.

A step other than the test run is red (build, wrapper check, doc-tests or classification); read the run.

Done when: each is green on main, or pinned on a row that owns it, and
the cause is traced to PR 8539 or to a merge beside it.

## Closed

One red, three reports: the `doc-tests` step failed on
`crates/pncad/src/guide.rs - guide::selecting` (lines 247 and 295),
E0063, missing field `member` in a `ProfileEdgeRef::Piece` literal of
`docs/guide/selecting.md`. PR 8505 (`repeat/a-profile-piece-name-carries-its-member`)
added the field and seeded `editor-core`, so pncad's doctests ran only in
its closure; PRs 8517 and 8539 merged beside it and inherited the red.
Fixed on main by f04d5faa96 (2026-12-06, the two literals name their
member); no closure run has been red since.
