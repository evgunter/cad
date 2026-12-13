---
id: a-test-recorded-only-as-a-mark-is-assumed-not-to-change-the-build
kind: issue
title: a test recorded only as a mark is assumed not to change the build
status: open
opened: 2026-12-13
priority: P3
cost: M
---


Filed by BOXFINISH, from the design fork on what turned at a node
(three designers; reports under `probe/briefs/fork-turn/` on the
branch `boxfinish/briefs`).

A box leaf certifies when it decides exactly what the witness decided:
E6 compares the two runs' DECISIONS (`docs/ERROR-DESIGN.md` E6;
`VerdictVector` in `crates/editor-core`). Marks are deliberately left
out of that comparison. A mark (`geom_core::k_stats::mark_outcome`,
`mark_candidates`) records how an unlogged shortcut test answered or
which candidates a pruning query handed on, and its answer depends on
the box's width by construction, so comparing marks would refuse
leaves that build exactly what the witness builds.

That is sound only if **no test recorded as a mark alone changes what
is built while every decision stays equal**. Nothing checks it. The
blend's marked threshold tests are where it could fail:
`sweep::blend::reach::sure`, `sure_below` and `fine` compare an
interval bound against a threshold and steer which readings are taken
next, and `sure`'s own doc says a marked test "that turned out not to
steer costs only a step on the path".

What was checked, by reading, and by whom is on the fork's reports:
in `surgery::strip_reading` every branch a marked threshold steers
shows either in a logged decision (Inside logs a `classify`), in the
standing (Crossing returns `Err`), or builds nothing different (Bound).
No counterexample was found. Not checked: `settle`, the callers of
`strip_reading`, and every other `mark_outcome` site (the fork counted
`nary.rs` `HULLS_MEET` and `ops.rs` `WALK_PAIRS_BOXES`, box prunes,
beside the blend's three).

Wanted: an audit of every `mark_outcome` site for a branch that
changes the build and logs no decision. If one exists, the repair is
at that site (log the test as a choice, so a straddling interval
escalates and the leaf bisects), not in the certificate.
