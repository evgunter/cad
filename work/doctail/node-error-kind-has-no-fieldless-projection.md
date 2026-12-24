---
id: node-error-kind-has-no-fieldless-projection
kind: issue
title: drive, mc and stackup render a node refusal to prose at the door, though NodeErrorKind::class() exists to carry its class
status: open
opened: 2026-09-11
priority: P4
cost: M
---

`NodeErrorKind` (`crates/editor-core/src/eval/mod.rs`) is a typed refusal, and
three doors hold one and render it to prose before their consumer sees it:

- `drive.rs`, `DriveRefusal::WitnessDoesNotBuild { node, cause }`;
- `mc.rs`, `NominalDoesNotBuild { cause }`;
- `stackup.rs`, `MeasureRefused` and its siblings.

Each `cause` is a rendered `crate::Sentence`, so a consumer that wants to
branch on the reason has only words.

The projection this row first asked for exists: `NodeErrorKind::class()` answers
a fieldless `NodeErrorClass` (`eval/class.rs`, guarded against drift; pncad-py's
`node_error_tag` reads it). What is left is which typed carriage each door
takes: `NodeRefusal` itself, or `NodeErrorClass` beside the sentence (the
`PartFault::PartProduct` shape).
