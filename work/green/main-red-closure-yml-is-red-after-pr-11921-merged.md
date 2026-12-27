---
id: main-red-closure-yml-is-red-after-pr-11921-merged
kind: issue
title: main red: closure.yml is red after PR 11921 merged (editor-core::all every_node_refusal_renders_within_the_budget)
status: closed
opened: 2026-12-27
priority: P1
closed: 2026-12-27
pr: 11937
---


`closure.yml` went red on PR 11921 after it merged (https://github.com/evgunter/cad/actions/runs/52144823979). That
run tests the dependent closure less the crates the PR seeds, outside
`gate ok`, so the gate was green when the PR merged.

Failing tests:

- `editor-core::all refusal_concision_chains::every_node_refusal_renders_within_the_budget`

Done when: each is green on main, or pinned on a row that owns it, and
the cause is traced to PR 11921 or to a merge beside it.

## The cause (2026-12-27, BOXFINISH)

`Profile/MeetingUndecided` renders 81 words over the budget of 75. The sentence that is too long is `SMOOTH_JOINT_ENDING` in
`crates/profile/src/validate.rs`, written in 8bc883c894e and merged with PR 11796 (OVOID), 17:23Z, ahead of PR 11921. PR 11921
does not touch it. The cure is a shorter sentence there, or the arm's own entry in `OVER_BUDGET` if every word earns its place.

## Closed

The sentence is shorter and asks for the same two things. It is within the budget, and `OVER_BUDGET` did not grow.
