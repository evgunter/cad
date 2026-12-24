---
id: engine-refusals-give-no-recourse-and-name-raw-node-ids
kind: issue
title: A clearance's refusals and verdicts, now read by users, give no recourse and name faces by slot key, a sole body as 'body 0' and bounds in raw metres
status: open
opened: 2026-11-02
priority: P2
cost: M
---

A clearance assertion's refusals and verdicts are read by a user: in the
viewer's Properties row and Checks window, and through pncad's
`ClearanceOutcome`. Their sentences were written for engine test rows.
The words live in `EngineRefusal::say` (`crates/topo/src/clearance.rs`)
and in `ClearanceRefusal`'s `Say` and `ClearanceReport::render`
(`crates/editor-core/src/clearance.rs`). One pass over them should settle
the five points below.

**No recourse.** The engine's arms say what stopped the sweep and not
what the author can do. `NotADistance`, `EmptyBand` and
`NeedsCertifyingLane` already end in a `Recourse:`. Give each engine arm
one in the shell op's mould (`cavity_refusal_ending`,
`crates/topo/src/shell.rs`): the geometry's lever, not yet built, or the
kernel's defect.

**A raw node id at one door.** The viewer and `pncad::analysis` render
through the document's speaker. `pncad-py`'s `Value.assertion`
(`crates/pncad-py/src/py/value.rs`) holds no document and renders by tag.
It wants the document, or the sentence `clearances_at_nominal` has
already spoken.

## Merged from a-clearance-refusal-says-body-0-of-a-node

The `Engine` arm says `body {i} of {node}` for a node's only body too,
where the viewer (`tree::DrawnBody`) says the node alone for its first
body and `body N of …` past it. One body-scope phrase in
`editor_core::spoken`, read by both, keeps one rule.

## Merged from clearance-bound-refusals-say-their-bound-in-raw-metres

`NotADistance` and `EmptyBand` print the bound as a bare `f64`: `≥ -1 mm`
reads "the bound -0.001 is not a distance". Say it as a length, or carry
it typed so that a consumer spells it in its own notation.

## Merged from a-refusal-names-faces-by-slot-keys-at-one-door-and-withholds-them-at-another

`EngineRefusal::say` names each face as `face FaceKey(3v1) of {side}`,
and the editor prints that to the user; `cavity_refusal_said`
(`crates/topo/src/shell.rs`) withholds the same keys as ones "the user
never saw". Take one policy: the stable name where the door has one, the
side alone where it has none, and the key only in the payload. The
shell's text also says "the search spent its budget" of a depth refusal
that ended at its first finding, where no search was spent.

## Merged from clearance-violated-verdict-names-its-pair-by-bare-keys

`ClearanceReport::render` says "face … of the first scope and face … of
the second" with each face by its key. It should follow the same policy.
`serialize` already labels the two sides.
