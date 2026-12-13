---
id: viewer-refusals-say-metres-and-carry-their-lever-as-prose
kind: issue
title: viewer's refusals format metres themselves and carry their lever as prose: the census after the failure value's first unit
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
and the profile junction cusp. This row is `viewer`'s share of the rest,
as the item asks: refusals that format a length or angle with a unit
word themselves, and refusals whose recourse is prose a door cannot offer.

Most hits here are suite messages (a test's own assertion text), not
refusals a person reads; triage them first. The ones a person reads are
the `combine.rs` step refusal and the `camera.rs` arms.

## Census (as of the branch `ux/failure-at-site`'s merge base)

Pattern A, a unit written after a formatted number
(`\{[^}"]*\} m\b`, `\} m[ ,.)]`, `\} rad\b`): 15 lines.

- `crates/viewer/src/widgets.rs`: 7
- `crates/viewer/src/sketch.rs`: 2
- `crates/viewer/src/camera.rs`: 2
- `crates/viewer/src/placement.rs`: 1
- `crates/viewer/src/scene.rs`: 1
- `crates/viewer/src/combine.rs`: 1
- `crates/viewer/src/pane/view.rs`: 1

Pattern B, a recourse written as prose (`Recourse: ` literals and
`*_RECOURSE: &str` constants): 2 lines.

- `crates/viewer/src/app.rs`: 1
- `crates/viewer/src/tree.rs`: 1

**What the patterns cannot match.** A unit written by a separate
`write_str`, a `concat!`, or a helper (`Measured`, `ClassifiedMargin`'s
`Display`, `{:e}` margins with no unit word: 17 `{:e}` lines
here, the second pass); a recourse built from `format!` pieces with no
`Recourse:` literal; and test-module messages, which the patterns count
and which are no refusal (triage drops them). The counts are a census,
not a hit list of defects.

## What to do

Per decision: tell its numbers through `geom_core::Told`, write its story
apart (`fn story(&self) -> Option<geom_core::Story<L>>`, `L` the
decision's closed lever set), and have `editor-core` resolve the levers
(`NodeError::failure`). `scripts/gates/told-quantity-fields.uncovered`
lists the crate until its number arms are done (TOLD's
`patherror-display-renders-float-noise`, step 3, is the number half).
