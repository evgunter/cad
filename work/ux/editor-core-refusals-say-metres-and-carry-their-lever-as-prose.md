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

## Census (at `ux/failure-at-site`'s head, 2026-12-13)

Pattern A, a unit written after a formatted number
(`\{[^}"]*\} m\b`, `\} m[ ,.)]`, `\} rad\b`): 7 lines, of
which 2 sit in a test module (after the file's first
`#[cfg(test)]`) and are no refusal. The 5 production lines:

- `crates/editor-core/src/clearance.rs:475`
- `crates/editor-core/src/mate.rs:1178`
- `crates/editor-core/src/mate.rs:1195`
- `crates/editor-core/src/mate.rs:1201`
- `crates/editor-core/src/mate.rs:1202`

The production hits are refusals that format their own unit word:
`crates/editor-core/src/mate.rs:1178`, `:1195`, `:1201-1202` (a mate's
lever and reach said in "m"), and `crates/editor-core/src/clearance.rs:475`
(a clearance report line). Beyond the pattern, the readers of
`NodeError::kind_spoken` hand a node's whole sentence on with its told
runs and no notation, so their surface says them in its working
notation, never the failing node's own units (the unit rule):
`crates/editor-core/src/drive.rs:1412` and `:2281`,
`crates/editor-core/src/eval/mod.rs:611`, and
`crates/pncad/src/analysis.rs:230`. The viewer's `session/range.rs`
("fails (…)") draws one of these.

Pattern B, a recourse written as prose (`Recourse: ` literals and
`*_RECOURSE: &str` constants): 87 lines, by file. Each is a
lever said in words, which a door cannot offer:

- `crates/editor-core/src/mate.rs`: 20
- `crates/editor-core/src/decision.rs`: 16
- `crates/editor-core/src/eval/mod.rs`: 8
- `crates/editor-core/src/checks.rs`: 6
- `crates/editor-core/src/refactor.rs`: 5
- `crates/editor-core/src/pose.rs`: 5
- `crates/editor-core/src/coincide.rs`: 5
- `crates/editor-core/src/clearance.rs`: 3
- `crates/editor-core/src/program.rs`: 3
- `crates/editor-core/src/names/emit.rs`: 3
- `crates/editor-core/src/part.rs`: 2
- `crates/editor-core/src/spoken/sentence.rs`: 2
- `crates/editor-core/src/meta/mod.rs`: 2
- `crates/editor-core/src/mate/reach.rs`: 2
- `crates/editor-core/src/edit.rs`: 1
- `crates/editor-core/src/measure.rs`: 1
- `crates/editor-core/src/expr.rs`: 1
- `crates/editor-core/src/persist/mod.rs`: 1
- `crates/editor-core/src/eval/wire/pose.rs`: 1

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

The census's pattern A lines have moved, and it still holds. In
`crates/editor-core/src/mate.rs` they are the arms `OutOfRange`,
`BelowZeroBand` and `PastRoundingReach` of one `Say`: each writes `{x} m`
into the sentence, and the last two write their `Recourse:` in the same
string, so one change to the three covers both patterns there. In
`clearance.rs` the hits are lines of the printed report (the verdict arms,
`ClearanceVerdict::Crosses` among them, which says two distances in `{:.3e}
m`), and not refusals.
