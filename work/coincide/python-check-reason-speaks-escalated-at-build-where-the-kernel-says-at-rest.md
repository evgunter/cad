---
id: python-check-reason-speaks-escalated-at-build-where-the-kernel-says-at-rest
kind: issue
title: CheckFinding.reason speaks an escalated at-rest finding at Reading::Build where the kernel's own sentence uses Reading::AtRest
status: closed
opened: 2026-12-05
closed: 2026-12-24
pr: 10517
priority: P3
cost: E
---


Found by BIND's façade audit (`the-python-facade-holds-code-that-is-not-a-call-to-the-rust-facade`).

`crates/pncad-py/src/check_payload.rs` `check_payload` renders a `CheckEvidence::Escalated`
finding's `reason` as `source.render(Reading::Build)`. The kernel's own sentence for the same arm
(`editor-core/src/checks.rs`, `evidence_story`) reads its recourse at `Reading::AtRest`. So
`CheckFinding.reason` and `str(finding)` give different recourse for one finding. `Unsupported`
agrees: both sides use `Build`.

The cause is that the binding chooses which reading a refusal is spoken at. `NotAtRest` exposes
only `errors.first()`, and `py/mesh.rs` `tessellate_err` picks `AtRest` too.

What fixing it is: a `CheckEvidence::reason()` in editor-core that holds each arm's sentence at
its own reading, which the binding then projects.

## Closed

PR 10517 retires `CheckEvidence::Escalated` and `Unsupported`, so there is no
such finding to speak at two readings. `NotAtRest`, the arm left, is read at
rest on both sides.
