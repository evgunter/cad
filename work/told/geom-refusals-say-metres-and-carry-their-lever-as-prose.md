---
id: geom-refusals-say-metres-and-carry-their-lever-as-prose
kind: issue
title: geom's refusals format metres themselves and carry their lever as prose: the census after the failure value's first unit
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
and the profile junction cusp. This row is `geom`'s share of the rest,
as the item asks: refusals that format a length or angle with a unit
word themselves, and refusals whose recourse is prose a door cannot offer.

## Census (at `ux/failure-at-site`'s head, 2026-12-13)

Pattern A, a unit written after a formatted number
(`\{[^}"]*\} m\b`, `\} m[ ,.)]`, `\} rad\b`): 2 lines, of
which 0 sit in a test module (after the file's first
`#[cfg(test)]`) and are no refusal. The 2 production lines:

- `crates/geom/src/curves/compose.rs:240`
- `crates/geom/src/curves/compose.rs:247`


Pattern B, a recourse written as prose (`Recourse: ` literals and
`*_RECOURSE: &str` constants): 9 lines, by file. Each is a
lever said in words, which a door cannot offer:

- `crates/geom/src/curves/fit.rs`: 7
- `crates/geom/src/surfaces/radius.rs`: 2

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

What the two lines are now: `ComposeError::SeamGap` and `ComposeError::SeamNotTangent` in `crates/geom/src/curves/compose.rs`. Their payloads are bare `f64`s written through `geom_core::Readable` with " m" after, so they are already short numbers, always in metres.

Pattern A misses others written through `Readable`: `ComposeError` has a third (`total`), and `curves/fit.rs` (`tolerance`) and `curves/one_foot.rs` (`last`) have more. I did not check the dimension of those.

The recourses in `curves/fit.rs` are about the caller's data (supply the missing samples, drop the duplicate point, make every row agree). One of the two in `surfaces/radius.rs` is a test's assertion.

Next step: convert the `f64` fields to `Told`, counting by uses of `Readable` and not by Pattern A.
