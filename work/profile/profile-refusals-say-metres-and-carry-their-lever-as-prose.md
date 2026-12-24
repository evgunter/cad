---
id: profile-refusals-say-metres-and-carry-their-lever-as-prose
kind: issue
title: profile's refusals format metres themselves and carry their lever as prose: the census after the failure value's first unit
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
and the profile junction cusp. This row is `profile`'s share of the rest,
as the item asks: refusals that format a length or angle with a unit
word themselves, and refusals whose recourse is prose a door cannot offer.

Done in the first unit: `PathError::JunctionCusp` writes its story apart
(`PathError::story`, `PathLever`), and `ReplayError` already tells in a
notation. `ProfileError` (validation) has no `Tell` at all, so
`NodeErrorKind::Profile` and `RepeatedProfile` still say it in metres.

## Census (at `ux/failure-at-site`'s head, 2026-12-13)

Pattern A, a unit written after a formatted number
(`\{[^}"]*\} m\b`, `\} m[ ,.)]`, `\} rad\b`): 4 lines, of
which 4 sit in a test module (after the file's first
`#[cfg(test)]`) and are no refusal. The 0 production lines:

- none


Pattern B, a recourse written as prose (`Recourse: ` literals and
`*_RECOURSE: &str` constants): 33 lines, by file. Each is a
lever said in words, which a door cannot offer:

- `crates/profile/src/path.rs`: 18
- `crates/profile/src/fillet_recourse.rs`: 11
- `crates/profile/src/validate.rs`: 4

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

## Merged from `profiles-validation-refusals-print-two-margins-exactly` (2026-12-24, tracker clean-up)

`ProfileError::ArcBelowSceneResolution` (`crates/profile/src/validate.rs`) writes `{margin}` and `{headroom}` through `MarginDiag`'s own `Display`: every digit of the float, and no unit word, which is why the census's patterns above miss it. Establish what dimension the two are before telling them.
