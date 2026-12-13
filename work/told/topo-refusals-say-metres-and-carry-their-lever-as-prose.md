---
id: topo-refusals-say-metres-and-carry-their-lever-as-prose
kind: issue
title: topo's refusals format metres themselves and carry their lever as prose: the census after the failure value's first unit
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
and the profile junction cusp. This row is `topo`'s share of the rest,
as the item asks: refusals that format a length or angle with a unit
word themselves, and refusals whose recourse is prose a door cannot offer.

## Census (as of the branch `ux/failure-at-site`'s merge base)

Pattern A, a unit written after a formatted number
(`\{[^}"]*\} m\b`, `\} m[ ,.)]`, `\} rad\b`): 72 lines.

- `crates/topo/src/shell.rs`: 10
- `crates/topo/src/replace_face.rs`: 7
- `crates/topo/src/props.rs`: 6
- `crates/topo/src/session_box.rs`: 6
- `crates/topo/src/splitting/containment.rs`: 4
- `crates/topo/src/boxes.rs`: 4
- `crates/topo/src/link/cone_fuzz.rs`: 4
- `crates/topo/src/boolean/section_cert_rows.rs`: 3
- `crates/topo/src/boolean/section_cert/cone_pair_search.rs`: 3
- `crates/topo/src/transform.rs`: 2
- `crates/topo/src/boolean/slit.rs`: 2
- `crates/topo/src/injective.rs`: 2
- and 18 more files

Pattern B, a recourse written as prose (`Recourse: ` literals and
`*_RECOURSE: &str` constants): 389 lines.

- `crates/topo/src/validate.rs`: 73
- `crates/topo/src/boolean/refusal_routes.rs`: 56
- `crates/topo/src/boolean/mod.rs`: 38
- `crates/topo/src/shell.rs`: 19
- `crates/topo/src/euler.rs`: 18
- `crates/topo/src/replace_face.rs`: 17
- `crates/topo/src/census.rs`: 15
- `crates/topo/src/chord_join.rs`: 12
- `crates/topo/src/contain.rs`: 12
- `crates/topo/src/attach.rs`: 12
- `crates/topo/src/splitting/finish.rs`: 11
- `crates/topo/src/solid_contain.rs`: 11
- and 30 more files

**What the patterns cannot match.** A unit written by a separate
`write_str`, a `concat!`, or a helper (`Measured`, `ClassifiedMargin`'s
`Display`, `{:e}` margins with no unit word: 536 `{:e}` lines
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
