---
id: a-duals-tangent-holds-a-compiled-count-of-slots
kind: unit
title: A dual's tangent holds a compiled count of slots: the tangent is a type parameter, today's one slot is one case, and an evaluation states which parameter each slot carries
status: dispatched
opened: 2026-12-06
priority: P1
cost: H
parent: a-replay-finish-admits-a-body-the-builds-own-finish-refuses
branch: boxfinish/dual-slots
---


Cut from `a-replay-finish-admits-a-body-the-builds-own-finish-refuses` (Ev, PR 8350). The two designers' cuts as delivered: `probe/briefs/fork-replay-finish/build-cut-opus.md` and `build-cut-fable.md` on `boxfinish/briefs`; the probe's evidence: `probe/briefs/M27-report.md`, `probe3-dual-side-census.md` and its appendix, `fork-replay-finish/probe3-bound-both-cases.md`.

## What it makes true

The dual's tangent is a type parameter with today's one slot as one case, compiled at chosen counts; `ContentBits` at a dual feeds every slot; an evaluation states which parameter each slot carries (the seed becomes a list of slot and parameter). DUAL-DESIGN DL1's "a count of slots per number fixed when the kernel is compiled" and DL2's key sentence become true of the tree.

- **Ground**: geom-core `dual.rs` whole (every derivative formula, through whatever the tangent needs to be: scale, add, the kink rules), the kink Jacobian, and the impls for a dual in geom-brep, topo and editor-core (about fifteen, per the probe).
- **Independent of the map unit**: it reshapes only the scalar.

## Its review tries to falsify

- At one slot the corpus is bit-identical to today's dual, value and tangent.
- At K slots, slot i equals the one-slot build seeded on parameter i, bit for bit, at every kink rule (abs, min, max, the select, a root at zero, atan2): a kink chooses once, on the value.
- Two seedings never share a memo entry unless every slot's bits agree.

## It owes

Build time at each compiled count against a plain build and against one slot (K = 1, 2, 4 at least): it prices the counts to compile, and is one of the three parts of the undertaking's figure.

Measured 2026-12-06 (release, one machine, median of 5, summed over the Band-4 corpus documents with parameters): one slot 0.47 of an `f64` build and the merge base's speed within noise; two slots 1.16×, four 1.29×, eight 1.74× a one-slot build. The tour plate (3 parameters): four slots 1.20–1.29×, eight about 1.6×. A reviewer at opt-level 1: four 1.18×, eight 1.61×. Compiled: 4 and 8.

**Tier**: letter H; dual review. Every derivative formula is re-spelled over the tangent, and the memo's soundness at several slots is a wrong-answer risk no single read believes.
