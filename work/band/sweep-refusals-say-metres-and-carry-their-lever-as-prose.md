---
id: sweep-refusals-say-metres-and-carry-their-lever-as-prose
kind: issue
title: sweep's refusals format metres themselves and carry their lever as prose: the census after the failure value's first unit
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
and the profile junction cusp. This row is `sweep`'s share of the rest,
as the item asks: refusals that format a length or angle with a unit
word themselves, and refusals whose recourse is prose a door cannot offer.

Done in the first unit: `BlendError::FaceClearanceUncertified` tells its
numbers through `geom_core::Told` and writes its story apart
(`BlendError::story`, `BlendLever`), and `BlendError::told_at` keeps the
whole refusal unformatted for `editor-core`. Every other `BlendError` arm
still writes `{} m` or a `ClassifiedMargin` in metres, and its recourse as
a `FILLET3_*_RECOURSE` sentence; the knife, ball-room and spine arms have
a size lever whose bound the decision holds.

## Census (as of the branch `ux/failure-at-site`'s merge base)

Pattern A, a unit written after a formatted number
(`\{[^}"]*\} m\b`, `\} m[ ,.)]`, `\} rad\b`): 18 lines.

- `crates/sweep/src/blend/mod.rs`: 9
- `crates/sweep/src/blend/junction.rs`: 2
- `crates/sweep/src/blend/reach.rs`: 2
- `crates/sweep/src/revolve/tube.rs`: 2
- `crates/sweep/src/extrude.rs`: 1
- `crates/sweep/src/blend/open/end_face.rs`: 1
- `crates/sweep/src/test_support/rims.rs`: 1

Pattern B, a recourse written as prose (`Recourse: ` literals and
`*_RECOURSE: &str` constants): 95 lines.

- `crates/sweep/src/blend/mod.rs`: 48
- `crates/sweep/src/skin.rs`: 17
- `crates/sweep/src/loft.rs`: 9
- `crates/sweep/src/revolve/mod.rs`: 6
- `crates/sweep/src/path_sweep.rs`: 5
- `crates/sweep/src/swept.rs`: 4
- `crates/sweep/src/revolve/tube.rs`: 3
- `crates/sweep/src/extrude.rs`: 2
- `crates/sweep/src/lib.rs`: 1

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
