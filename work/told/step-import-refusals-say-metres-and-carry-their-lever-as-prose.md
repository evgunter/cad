---
id: step-import-refusals-say-metres-and-carry-their-lever-as-prose
kind: issue
title: step-import's and step-export's refusals format metres themselves and carry their lever as prose
status: open
opened: 2026-12-13
priority: P2
cost: M
refs: [a-failure-reads-in-kernel-vocabulary]
---


## Finding

The first unit of `a-failure-reads-in-kernel-vocabulary` made a node's
failure one value (`editor_core::Failure`): a headline and an account
written once per decision in the kernel (`geom_core::Story`), told
quantities kept unformatted into `editor-core`'s `Sentence`
(`Run::Told`), and the levers as data (`FailureLever`), offered by the
viewer's `recourse` map. It did two decisions: the blend clearance screen
and the profile junction cusp. This row is `step-import`'s share of the rest,
as the item asks: refusals that format a length or angle with a unit
word themselves, and refusals whose recourse is prose a door cannot offer.

## Census (at `ux/failure-at-site`'s head, 2026-12-13)

Pattern A, a unit written after a formatted number
(`\{[^}"]*\} m\b`, `\} m[ ,.)]`, `\} rad\b`): 22 lines, of
which 18 sit in a test module (after the file's first
`#[cfg(test)]`) and are no refusal. The 4 production lines:

- `crates/step-import/src/error.rs:639`
- `crates/step-import/src/error.rs:697`
- `crates/step-import/src/snap.rs:178`
- `crates/step-import/src/snap.rs:560`


Pattern B, a recourse written as prose (`Recourse: ` literals and
`*_RECOURSE: &str` constants): 11 lines, by file. Each is a
lever said in words, which a door cannot offer:

- `crates/step-import/src/interpret.rs`: 7
- `crates/step-import/src/error.rs`: 3
- `crates/step-import/src/normalize.rs`: 1

**What the patterns cannot match.** A unit written by a separate
`write_str`, a `concat!`, or a helper (`Measured`, `ClassifiedMargin`'s
`Display`, a `{:e}` margin with no unit word); a recourse built from
`format!` pieces with no `Recourse:` literal. The first-`#[cfg(test)]`
split misfiles a production item written after a file's test module.

## What to do

Per decision: tell its numbers through `geom_core::Told`, write its story
apart (`fn story(&self) -> Option<geom_core::Story<L>>`, `L` the
decision's closed lever set), and have `editor-core` resolve the levers
(`NodeError::failure`). `scripts/gates/told-quantity-fields.uncovered`
lists the crate until its number arms are done (TOLD's
`patherror-display-renders-float-noise`, step 3, is the number half).

## Merged from step-export-refusals-say-metres-and-carry-their-lever-as-prose

`step-export` has one such line, `crates/step-export/src/writer.rs:1081` at the census's head, and no recourse written as prose.

## Read 2026-12-26 (nothing run)

What the four lines are now. In `error.rs` one writes ε_in itself, the run's coincidence distance, and the other a margin that falls inside ε_in; both use `{:e}`. In `snap.rs` both are `format!` strings handed to `unsolved` (the distance a relation's constructions leave, and how far a surface was moved), so the number is text before the refusal is built. Those two need a payload that holds the number before `Told` can reach them.

The recourses are built the same way: `ambiguous_ending` (`interpret.rs`) returns a `String` with a metre offer for ε_in inside it, spelled through `geom_core::Readable`. Pattern A does not match it, so the census undercounts here.

`step-export`'s one line is not a refusal. `writer.rs` writes "spiric edges approximated to {bound:e} m" into the exported file's own description, which has no reader's notation. It likely needs no conversion.
