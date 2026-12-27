---
id: main-red-closure-yml-is-red-after-pr-11921-merged
kind: issue
title: main red: closure.yml is red after PR 11921 merged (editor-core::all every_node_refusal_renders_within_the_budget)
status: open
opened: 2026-12-27
priority: P1
---


`closure.yml` went red on PR 11921 after it merged (https://github.com/evgunter/cad/actions/runs/52144823979). That
run tests the dependent closure less the crates the PR seeds, outside
`gate ok`, so the gate was green when the PR merged.

Failing tests:

- `editor-core::all refusal_concision_chains::every_node_refusal_renders_within_the_budget`

Done when: each is green on main, or pinned on a row that owns it, and
the cause is traced to PR 11921 or to a merge beside it.

**Traced (CIW, 2026-12-27): it is not PR 11921's.** That PR changes K samples
and no text. The refusal is `Profile/MeetingUndecided`, 81 words against 75.
Its words came with commit 8bc883c894e ("A joint whose bends agree validates,
and a fold's refusal says what helps").
