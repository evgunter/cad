---
id: a-paths-bend-has-no-button-of-its-own
kind: issue
title: viewer: a path's bend has no button of its own, and an arc picked from the menu does not go on from the leg before it
status: closed
opened: 2026-12-25
priority: P1
cost: M
refs: [a-paths-corner-is-rounded-only-by-rewriting-its-steps]
branch: doors/a-bend-of-its-own
closed: 2026-12-25
pr: 10931
---

Found by bending a pipe as somebody new to it, in the review of PR 10516.

**A bend is four gestures.** After a leg it is `Add step`, the verb menu,
`continue smoothly`, and `Add step` again.

**`tangent arc to` ends at an absolute point** (`verb TangentArcTo` in
`crates/profile/src/path/program.rs`). When an earlier leg is lengthened
or turned, the arc still ends where it did, so its radius and its sweep
change. A longer first leg folds the bend back through most of a circle,
and the sweep builds with nothing said.

**`arc` straight after a leg is a corner.** The kernel reads an arc that
does not follow `continue smoothly` as a sharp joint, whatever its
numbers. The sweep refuses a default section there, and the way out takes
a person through three refusals.

**What to do**: a button beside `Add step` that writes the two steps as
one edit; `tangent arc to` says in a path that its end stays; and the
refusal at a corner that an arc makes offers the bend as an act. A menu
row goes on writing the one step that it names, so `arc` stays as it is.

**Done when** a pipe is `Add step`, `Add bend`, `Add step`, `Sweep…`, one
undo takes the bend back, and a corner that an arc makes is bent by one
press.
