---
id: editor-core-refusals-say-metres-and-carry-their-lever-as-prose
kind: issue
title: editor-core's refusals format metres themselves and carry their lever as prose: the census after the failure value's first unit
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
and the profile junction cusp. This row is `editor-core`'s share of the rest,
as the item asks: refusals that format a length or angle with a unit
word themselves, and refusals whose recourse is prose a door cannot offer.

Done in the first unit: `NodeErrorKind`'s `Blend` and `ProfileReplay`
arms keep the kernel's sentence as told text (`ToldText`), and
`NodeError::failure` resolves the blend clearance and junction cusp
stories. Every other arm of `impl Say for NodeErrorKind` writes its kernel
refusal through `render(Reading::Build)` or `{}` (the extrude, revolve,
tube, split, boolean, shell, mate arms), so it reaches the reader in
metres, and `Recourse:` sentences it writes itself (`StoodBy::recourse`,
`ProfileLaneReplay`) are prose a door cannot offer.

## Census (as of the branch `ux/failure-at-site`'s merge base)

Pattern A, a unit written after a formatted number
(`\{[^}"]*\} m\b`, `\} m[ ,.)]`, `\} rad\b`): 7 lines.

- `crates/editor-core/src/mate.rs`: 4
- `crates/editor-core/src/coincide/replay.rs`: 1
- `crates/editor-core/src/resolve/pick.rs`: 1
- `crates/editor-core/src/clearance.rs`: 1

Pattern B, a recourse written as prose (`Recourse: ` literals and
`*_RECOURSE: &str` constants): 87 lines.

- `crates/editor-core/src/mate.rs`: 20
- `crates/editor-core/src/decision.rs`: 16
- `crates/editor-core/src/eval/mod.rs`: 8
- `crates/editor-core/src/checks.rs`: 6
- `crates/editor-core/src/refactor.rs`: 5
- `crates/editor-core/src/pose.rs`: 5
- `crates/editor-core/src/coincide.rs`: 5
- `crates/editor-core/src/clearance.rs`: 3
- `crates/editor-core/src/names/emit.rs`: 3
- `crates/editor-core/src/program.rs`: 3
- `crates/editor-core/src/spoken/sentence.rs`: 2
- `crates/editor-core/src/meta/mod.rs`: 2
- and 7 more files

**What the patterns cannot match.** A unit written by a separate
`write_str`, a `concat!`, or a helper (`Measured`, `ClassifiedMargin`'s
`Display`, `{:e}` margins with no unit word: 39 `{:e}` lines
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
