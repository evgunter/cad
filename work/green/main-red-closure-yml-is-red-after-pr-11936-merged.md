---
id: main-red-closure-yml-is-red-after-pr-11936-merged
kind: issue
title: main red: closure.yml is red after PR 11936 merged (editor-core::all every_node_refusal_renders_within_the_budget)
status: closed
opened: 2026-12-27
priority: P1
closed: 2026-12-28
---


`closure.yml` went red on PR 11936 after it merged (https://github.com/evgunter/cad/actions/runs/52156258209). That
run tests the dependent closure less the crates the PR seeds, outside
`gate ok`, so the gate was green when the PR merged.

Failing tests:

- `editor-core::all refusal_concision_chains::every_node_refusal_renders_within_the_budget`

Done when: each is green on main, or pinned on a row that owns it, and
the cause is traced to PR 11936 or to a merge beside it.

## Closed (2026-12-28, GREEN lane A): settled on main by BOXFINISH's PR 11937

The red run tested PR 11936's head `f9386c2220a`, which does not hold PR 11937
(`153d37bc8ed`, merged 11:01 PT on 12-27, fourteen minutes before PR 11936). Its
failure is the one that row cured:
`work/green/main-red-closure-yml-is-red-after-pr-11921-merged.md` read
`Profile/MeetingUndecided` at 81 words over 75, and so did this run (job
161278553455, `refusal_concision_chains.rs:632`), from `SMOOTH_JOINT_ENDING` in
`crates/profile/src/validate.rs`, which PR 11937 shortened. PR 11936 does not
touch it.

On main `7b1271a29d6`, `editor-core::all
refusal_concision_chains::every_node_refusal_renders_within_the_budget` passes at
the default ε, 1e-6 and 1.37e-12.
