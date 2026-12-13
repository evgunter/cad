---
id: a-duals-tangent-holds-a-compiled-count-of-slots
kind: unit
title: A dual's tangent holds a compiled count of slots: the tangent is a type parameter, today's one slot is one case, and an evaluation states which parameter each slot carries
status: closed
opened: 2026-12-06
priority: P1
cost: H
parent: a-replay-finish-admits-a-body-the-builds-own-finish-refuses
branch: boxfinish/dual-slots
closed: 2026-12-13
pr: 8532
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

Measured over the Band-4 corpus documents with parameters (sum of medians): one slot about 0.47 of an `f64` build; two slots 1.16×, four about 1.3×, eight about 1.7× a one-slot build; on the tour plate (3 parameters) four about 1.2–1.3×, eight about 1.6×. Compiled: 4 and 8. Re-measured by `editor-core`'s ignored `dual_slots::timing`.

**Tier**: letter H; dual review. Every derivative formula is re-spelled over the tangent, and the memo's soundness at several slots is a wrong-answer risk no single read believes.

## Closed

Landed as PR 8532 (2026-12-13). `Dual<T, D = T>` with a sealed `Tangent<T>`; one slot is `D = T` and `Slots<T, K>` is compiled for 4 and 8; every formula in `dual.rs` is the one-slot expression run per slot, and a kink chooses once, on the value. At one slot the Band-4 corpus is byte-identical to the merge base in value and tangent (35 documents, 1,039 runs); at K slots, slot `i` is the one-slot build seeded on parameter `i` through every operation in `dual.rs` and through the storing door (PR 9106), which this unit carries to a dual of any tangent.

What it does not make true, each its own row:

- Two sites decide by reading a dual's tangent, so the slot-`i` claim does not hold through them: `SolveScalar::zero_everywhere` (`work/msolve/a-mate-charts-aligned-test-at-a-dual-reads-every-slot-and-selects-by-tangent.md`, P1) and `SpanLocate::plain_constant` (`work/nurbs/a-duals-plain-constant-reads-every-slot-and-its-readers-select-by-tangent.md`, P1). Both predate slots and are pinned as present behaviour.
- A request of more than K parameters refuses (`SeedError::SlotUnrepresentable`); splitting it is the request unit's (`a-sensitivity-request-is-one-gated-build-and-the-record-goes`), which also holds the three points the reviews sent there.

The second-reviewer row is `docs/second-reviewer-log/rows/PR-8532.md`.
