---
id: pncad-py-refusals-say-metres-and-carry-their-lever-as-prose
kind: issue
title: pncad-py's refusals format metres themselves and carry their lever as prose: the census after the failure value's first unit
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
and the profile junction cusp. This row is `pncad-py`'s share of the rest,
as the item asks: refusals that format a length or angle with a unit
word themselves, and refusals whose recourse is prose a door cannot offer.

## Census (at `ux/failure-at-site`'s head, 2026-12-13)

Pattern A, a unit written after a formatted number
(`\{[^}"]*\} m\b`, `\} m[ ,.)]`, `\} rad\b`): 7 lines, of
which 0 sit in a test module (after the file's first
`#[cfg(test)]`) and are no refusal. The 7 production lines:

- `crates/pncad-py/src/py/quantity.rs:271`
- `crates/pncad-py/src/py/quantity.rs:315`
- `crates/pncad-py/src/py/quantity.rs:558`
- `crates/pncad-py/src/py/quantity.rs:622`
- `crates/pncad-py/src/py/value.rs:441`
- `crates/pncad-py/src/py/value.rs:685`
- `crates/pncad-py/src/py/value.rs:1252`


Pattern B, a recourse written as prose (`Recourse: ` literals and
`*_RECOURSE: &str` constants): 5 lines, by file. Each is a
lever said in words, which a door cannot offer:

- `crates/pncad-py/src/py/doc.rs`: 2
- `crates/pncad-py/src/py/each.rs`: 2
- `crates/pncad-py/src/tests.rs`: 1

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

Whether the seven Pattern A lines are refusals: none of the crate's current matches is one. The unit is written in the `__repr__` of `Length`, `Angle`, `WrittenLength` and `WrittenAngle` (`crates/pncad-py/src/py/quantity.rs`) and of `SideChange` and `ClearancePair` (`crates/pncad-py/src/py/value.rs`). `MassProperties` and `MassMeasurement` write m^3 and m^2 in theirs. These are a Python object's own text, canonical by its form, so the number half of this row has nothing found to convert.

Pattern B: the literals in `doc.rs` and `each.rs` stand, the one in `tests.rs` is a test's assertion, and `crates/pncad-py/src/py/path.rs`, `aimed`, has two more. Each is raised to a Python caller and says what to write in the script (drop `name=`, ask for a node the document holds). No door in the viewer would offer these, so whether they need a lever as data is the open point.

Next step: look for units the patterns cannot match. If none turn up, the crate's line in `scripts/gates/told-quantity-fields.uncovered` can likely go once its gate passes.
