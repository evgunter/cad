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

## Census (at `ux/failure-at-site`'s head, 2026-12-13)

Pattern A, a unit written after a formatted number
(`\{[^}"]*\} m\b`, `\} m[ ,.)]`, `\} rad\b`): 16 lines, of
which 12 sit in a test module (after the file's first
`#[cfg(test)]`) and are no refusal. The 4 production lines:

- `crates/viewer/src/camera.rs:341`
- `crates/viewer/src/camera.rs:480`
- `crates/viewer/src/combine.rs:2010`
- `crates/viewer/src/scene.rs:180`

Of the production hits, the ones a person reads are refusals that
format their own unit word: `crates/viewer/src/combine.rs:2010`
(the step that clears the body, "{clears} m"), and
`crates/viewer/src/camera.rs:341` and `:480` (a field of view and an
orbit said in "rad"). `scene.rs:180` is an invariant's panic text and
`pane/view.rs:844` a suite helper's. Fix the three; the rest are not
refusals.

Pattern B, a recourse written as prose (`Recourse: ` literals and
`*_RECOURSE: &str` constants): 2 lines, by file. Each is a
lever said in words, which a door cannot offer:

- `crates/viewer/src/app.rs`: 1
- `crates/viewer/src/nodes.rs`: 1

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

## Read 2026-12-26 (nothing run)

The census's three refusals are still there: the two in
`crates/viewer/src/camera.rs` ("a vertical field of view of {} rad", "orbit
by yaw {} rad, pitch {} rad"), and "the step that clears the body is {clears}
m", which has moved in `crates/viewer/src/combine.rs` (now near line 3342).
