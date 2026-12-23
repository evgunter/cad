---
id: a-joins-finish-drops-an-edge-tier-3-found-lying-on-a-face
kind: issue
title: A join's finish drops an edge tier 3 found lying on a face of its own solid, and the question refuses the body for a tangency instead
status: open
opened: 2026-12-23
priority: P2
---

## Finding

Tier 3 finds an edge lying on a face of its own solid inside the face's corner at a vertex (`crates/topo/src/edge_in_corner.rs`, `Along::Lies`) and hands it on (`EdgeOnFace`). `AtRestBody::validate` refuses it where no record backs it (`census::unbacked`). `validate_assembled`, the finish of a `⊔` and of a one-solid STEP file, drops it (`Coincidences::left_to_the_gate`, `crates/topo/src/validate.rs`).

Its census does not find it again. Pass 4 reads straight edges against planar faces and reports without refusing; a line in a cylinder or cone face is read too; a curved edge against a face is read by no pass. So nothing says the body holds the coincidence.

Shown by PR 9885's delta review: `closed(arch(0))`, 0.3 ε and 0.9 ε of `crates/step-import/tests/a_blade_over_a_floor.rs`, each alone in a file. The question refuses it: `EmbeddingUncertified`, `TangencyUnread` at the edge's vertex (PR 10025; the pair budget before it). The same bodies beside a second solid refuse `UnrecordedContact`.

## Why it matters

The body is refused, but not for what is wrong with it: the message asks about a tangency, and tier 3 had found an overlap. The refusal rests on the question having no fact of the edge.

Tier 3's facts do not hold the difference either: a vertex where an edge was found lying on a face reads the same as one with nothing along it (`Tier3Facts::edges_along` is empty at both), so a later reader cannot refuse for it.

## What might fix it (not built)

- `validate_assembled` calling `census::unbacked` on what tier 3 handed on, against the records carried in, as `validate` does. That is a few lines. It changes what a `⊔` refuses: check first that no door joins bodies whose coincidence its own later step records.
- Keeping the lying edge as a fact, for the question's readers. That is more: every carry of the facts would take it.

`a_blade_whose_edge_lies_on_the_floor_is_refused_as_an_unrecorded_overlap` pins today's answer at both finishes.
