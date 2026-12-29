---
id: mesh-refusals-say-metres-and-carry-their-lever-as-prose
kind: issue
title: mesh's refusals format metres themselves and carry their lever as prose: the census after the failure value's first unit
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
and the profile junction cusp. This row is `mesh`'s share of the rest,
as the item asks: refusals that format a length or angle with a unit
word themselves, and refusals whose recourse is prose a door cannot offer.

## Census (at `ux/failure-at-site`'s head, 2026-12-13)

Pattern A, a unit written after a formatted number
(`\{[^}"]*\} m\b`, `\} m[ ,.)]`, `\} rad\b`): 6 lines, of
which 0 sit in a test module (after the file's first
`#[cfg(test)]`) and are no refusal. The 6 production lines:

- `crates/mesh/src/types.rs:600`
- `crates/mesh/src/types.rs:612`
- `crates/mesh/src/types.rs:613`
- `crates/mesh/src/types.rs:614`
- `crates/mesh/src/types.rs:695`
- `crates/mesh/src/types.rs:697`


Pattern B, a recourse written as prose (`Recourse: ` literals and
`*_RECOURSE: &str` constants): 1 lines, by file. Each is a
lever said in words, which a door cannot offer:

- `crates/mesh/src/trimmed.rs`: 1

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

What the lines are now: two arms of `TessellateError`'s `Display` in `crates/mesh/src/types.rs`. `CertificateExceeded` writes a bound and the requested δ, and `UnresolvedWinding` a height and a rounding allowance, all with `{:e}`. `UnresolvedWinding` also writes its three corners as `({:e}, {:e}, {:e})` with no unit word, which Pattern A does not match and which are lengths too. `StepNotPositive` writes a step and a span in `{:e}` with no unit; I did not trace what they measure.

`CertificateExceeded` states an order (the bound is past δ), so it is a compared pair (`Told::beside`), not two single numbers.

The one recourse is a `note: &'static str` on `TessellateError::UnsupportedNurbsFace` (`trimmed.rs`, `from_parts`), so a lever needs a field on that variant or a variant of its own.

Next step: this is a small sweep, two or three variants' fields and one lever.
