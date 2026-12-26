---
id: a-sensitivity-request-is-one-gated-build-and-the-record-goes
kind: unit
title: A sensitivity request is one gated build with every parameter seeded, and the record, its binding and its refusals are deleted
status: open
opened: 2026-12-06
priority: P1
cost: H
parent: a-replay-finish-admits-a-body-the-builds-own-finish-refuses
---


Cut from `a-replay-finish-admits-a-body-the-builds-own-finish-refuses` (Ev, PR 8350). The two designers' cuts as delivered: `probe/briefs/fork-replay-finish/build-cut-opus.md` and `build-cut-fable.md` on `boxfinish/briefs`; the probe's evidence: `probe/briefs/M27-report.md`, `probe3-dual-side-census.md` and its appendix, `fork-replay-finish/probe3-bound-both-cases.md`.

## What it makes true

`stackup::sensitivities` reads a dual evaluation or builds one with every parameter seeded (⌈n/K⌉ builds past the largest compiled count); the chamber verdict binds to the build's own base; a product's at-rest report is the base's. DUAL-DESIGN DL3's "no second evaluation, no build identity and no per-node refusal", ERROR-DESIGN E4's mechanism, E5's `nominal` and E1 (b) become true of the tree.

- **Deleted, not adapted**: `of_record`; `evaluate_recorded`; `BoundToRecord`; `RecordBinding`; the part records' refusal sets; `NodeErrorKind::RecordRefused` and `RecordMispaired` (published by `pncad` and `pncad-py`); the report's build-identity binding and the drift comparison; the pass-to-pass threading in `stackup.rs`; `test_support::evaluate_bound` and every helper that builds a record to bind a dual; `scripts/gates/dual-doors-only-through-the-record.sh`. `OwnRecord` goes or is renamed for what it then means.
- **Closes with it**: ONECOPY's `topos-doors-at-a-dual-take-no-tier-3-evidence-by-type` and its parked ruling (theirs to close; a note is on their log).

## Its review tries to falsify

- Every sensitivity on the corpus equals today's, bit for bit.
- Nothing in production reads a second evaluation: no record type, no binding, no pin comparison left.
- A handed dual evaluation states its slots' parameters and is rebuilt, not misread, when they do not cover the request; n above the largest count builds ⌈n/K⌉ times and agrees.

## It owes

**The undertaking to Ev**: a request's cost in both of today's cases (a plain build in hand or not), on the corpus and the tour, at the chosen count. Worse than 1.1 to 1.5 plain builds goes back to Ev before it merges.

**Tier**: letter H; dual review. It deletes published surface and re-binds a verdict a user reads.

**How the undertaking's second case is taken.** No production code hands a plain build to `sensitivities` or the stack-up door (tests only; the tour passes none), and this unit deletes the parameter. "A plain build in hand" is therefore measured as a plain build followed by a request, in a test. And check which names actually leave the Python surface: the error kinds may be published there while the doors are not bound.

**From the slots unit (PR 8532), for this unit.** The seeding is `EvalOptions::seeding` (a list of parameters, each in the slot of its place), and a reader asks `Evaluation::seeding().tangent(&x, param)`; but `Dual`'s `deriv` field is public beside it, so "readers ask by parameter" is a convention: `x.slot(TangentSlot(0))` or `x.deriv` compiles at any reader. A seeding past the scalar's count refuses (`SeedError::SlotUnrepresentable`); nothing splits a request of more parameters than the count into ⌈n/K⌉ builds, which is this unit's. `verbs/src/mono_anchors.rs` anchors monomorphizations at `Dual<f64>` only: the compiled counts (4, 8) get anchors where this unit first instantiates them. The die has 106 continuous parameters: 14 builds at K = 8. Measured counts: four slots 1.29×, eight 1.74× a one-slot build (release, corpus sum).

- 2026-12-20 — moved from BOXFINISH to DUALFINISH by the track split (BOXFINISH log, 2026-12-20).

## Merged from `the-tours-stackup-cost-at-the-switch-is-not-measured` (2026-12-24, tracker clean-up)

The switch (PR 9610) measured the corpus only: 1.18 plain builds at one slot, 0.93 to 1.45 per document. The tour's three `stackup` calls (`demos/tour/src/tolerance.rs`) are not in the corpus and were not timed. Time them here, before and after this unit.


## Read 2026-12-26 (nothing run)

Not started, by the names: `evaluate_recorded`, `BoundToRecord`,
`OwnRecord`, `RecordBinding`, `RecordRefused`, `RecordMispaired`,
`EvalOptions::of_record`, `test_support::evaluate_bound` and
`scripts/gates/dual-doors-only-through-the-record.sh` are all still there,
and `stackup::sensitivities` still takes `of_record: Option<&Evaluation<f64>>`.

Sites the list above does not name: `pncad`'s `document.rs` re-exports
`BoundToRecord`, `OwnRecord`, `RecordMispairing` and `evaluate_recorded`;
the viewer matches the two error kinds in `nodes.rs` and `recourse.rs`;
`eval/class.rs` and `eval/class/witnesses.rs` hold a class for each;
`test_support` has its own `evaluate_recorded` and `evaluate_unbound` beside
`evaluate_bound`. `EvalOptions::pin` is what `of_record` sets for the
binding; whether another reader needs it was not looked at.
