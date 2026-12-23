---
id: node-error-kind-transform-has-no-producer
kind: issue
title: NodeErrorKind::Transform has no producer once a placement and the twist move what a value holds
status: open
opened: 2026-11-10
priority: P3
cost: M
---

Found by the ONEHOME rigid-motion lane (branch `onehome/rigid-motion`).

## What

A placement's read into a computing frame (`eval::Framed::read_in`)
and the computing frame's twist (`eval/wire.rs`, `twisted`) now move
what a value holds (`eval::Held::moved`, `topo::FinishedBody::moved`).
A motion's one refusal is the session box, which reaches the tree as
`NodeErrorKind::NotFinished`; its map refuses only a state a finished
body never holds (`topo::MoveError::under_a_motion`). So nothing
constructs `NodeErrorKind::Transform`
(`crates/editor-core/src/eval/mod.rs`) any more, although the arm is
still matched:
- by `eval/class.rs`;
- by `viewer/src/nodes.rs`;
- by `pncad-py/src/tags.rs` (`transform_error_tag`), with its tests;
- by `editor-core/tests/refusal_concision_chains.rs` (`transform()`).

`NodeErrorKind::Mirror` keeps a producer: the mirror
(`wire_mirror`) moves through `Held::moved_by`, and a re-minted row's
refusal is the map's own (`topo::MoveError::Map`), raised as `Mirror`.

## Repair shape

Delete the `Transform` arm, the `NodeErrorClass` arm it maps to and
every match on it. Re-pin the tag inventory. `topo::TransformError`
stays: it is `transform_rigid`'s and `mirror_body`'s, the mirror's
`Mirror` arm, and the STEP reader's `Placement`.

Moved from WIREREST to BORDERS on 2026-11-20, by `git mv`, when WIREREST merged into BORDERS: WIREREST held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one BORDERS carries.

**A motion refuses in two more ways (2026-12-14, PR 9225).** A motion
that squares a line's direction now derives that line's net rows again
at the finished door, and completion's refusal of one reaches the tree
as `NodeErrorKind::NotFinished` beside the session box. Its map also
refuses an image it cannot restate (`topo::TransformError::Unrestated`),
which `MoveError::under_a_motion` turns into `ValidationError::Unmovable`
like the map's other refusals. Neither constructs
`NodeErrorKind::Transform`, so this row's finding stands.
