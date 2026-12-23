---
id: shell-and-mirror-refusals-cite-keys-with-no-site-accessor
kind: issue
title: a shell's and a mirror's refusal cite the operand's faces and edges by key, and no accessor reads them out for a node's site
status: open
opened: 2026-11-30
priority: P2
cost: M
---


Found by `vgeom/node-failure-site`'s sweep. A node's refusal now carries
its site in its operands' names (`NodeErrorKind::site`,
`crates/editor-core/src/eval/site.rs`), read from the kernel's
`BooleanError::site` and `NaryRefusal::site` (`crates/topo/src/boolean/site.rs`).
A shell node's refusal, `NodeErrorKind::Shell` (`eval/mod.rs`, the
`Shell(Box<topo::ShellError<f64>>)` arm), wraps a `topo::ShellError`
whose arms cite the operand's faces and edges by key (about twenty key
fields in `crates/topo/src/shell.rs`, `pub enum ShellError`), and a
mirror's, `NodeErrorKind::Mirror`, wraps `topo::TransformError`, whose
`NullScaffold { edge }` (`crates/topo/src/transform.rs`) cites an edge.
Neither has a `site()` accessor, so the evaluator cannot say where
either refusal stands and `site()` answers empty for both.

Wanted: `ShellError::site()` and `TransformError::site()` in the shape of
`BooleanError::site` (entries of `EntityId` plus an optional point,
exhaustive with no catch-all arm). The evaluator then reads them through
`eval::site` as it reads a boolean's (`wire_shell` and the mirror's
door in `eval/wire.rs`), which is evaluator ground (BORDERS, TALLY)
and a small follow-up once the accessor lands.

## Met again in an exploratory drive (2026-12-23)

What it costs a person (`drive.rs`, main at `0561d22df`): a box shelled with a wall too thick is
refused with "two faces face each other across 0.03 m of material …", with no
face lit and no button to the thickness. A fillet too large on the same box
lights the face it runs out of and offers `radius…`, which puts the keyboard
in the value, and that one was fixed at the first try. The shell's lengths are
in metres in a document written in mm
(`ux/editor-core-refusals-say-metres-and-carry-their-lever-as-prose`).
