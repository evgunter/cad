---
id: geom-core-refusals-say-metres-and-carry-their-lever-as-prose
kind: issue
title: geom-core's refusals format metres themselves and carry their lever as prose: the census after the failure value's first unit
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
and the profile junction cusp. This row is `geom-core`'s share of the rest,
as the item asks: refusals that format a length or angle with a unit
word themselves, and refusals whose recourse is prose a door cannot offer.

## Census (at `ux/failure-at-site`'s head, 2026-12-13)

Pattern A, a unit written after a formatted number
(`\{[^}"]*\} m\b`, `\} m[ ,.)]`, `\} rad\b`): 18 lines, of
which 10 sit in a test module (after the file's first
`#[cfg(test)]`) and are no refusal. The 8 production lines:

- `crates/geom-core/src/linalg/rigid_motion.rs:2512`
- `crates/geom-core/src/tolerance.rs:216`
- `crates/geom-core/src/tolerance.rs:217`
- `crates/geom-core/src/tolerance.rs:359`
- `crates/geom-core/src/tolerance.rs:448`
- `crates/geom-core/src/tolerance.rs:456`
- `crates/geom-core/src/tolerance.rs:457`
- `crates/geom-core/src/tolerance.rs:545`


Pattern B, a recourse written as prose (`Recourse: ` literals and
`*_RECOURSE: &str` constants): 99 lines, by file. Each is a
lever said in words, which a door cannot offer:

- `crates/geom-core/src/predicate.rs`: 63
- `crates/geom-core/src/spline/knots.rs`: 17
- `crates/geom-core/src/spline/algebra.rs`: 9
- `crates/geom-core/src/linalg/rigid_motion.rs`: 7
- `crates/geom-core/src/linalg/unit_vec.rs`: 2
- `crates/geom-core/src/linalg/lsq.rs`: 1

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

What the eight lines are now. The `tolerance.rs` ones are the floor on ε (`EpsFloor`), the refusals of an inadmissible ε (including one from the environment variable), and the startup report (`ToleranceReport`), which is no refusal. Every length in them is the tolerance's or its floor, apart from the session box's diagonal. `an-indeterminates-sentence-is-composed-as-a-string-in-metres` says the tolerance's numbers are metres by rule and are built with `Told::of_the_tolerance`, so those should not change unit, only how they are spelled.

That leaves the one in `linalg/rigid_motion.rs` (a motion's rounding by its lever arm, past the run's rounding reach) as the only Pattern A line that would read differently in another notation. It states an order between two lengths, so it is a compared pair.

The rest of the crate's number half is the `{:e}` text in `predicate.rs`, which that other row holds.
