---
id: a-lower-bounds-box-dependent-refusal-gives-the-drive-no-cue
kind: issue
title: A lower bound over a wide box never cues the drive to bisect: it refuses budget, or prices a whole leaf as violated on one point
status: open
opened: 2026-11-02
priority: P2
cost: M
---


Found by the correctness re-verify of PR 6292 (R3, sure, probed;
https://github.com/evgunter/cad/pull/6292#issuecomment-6574195890).
Only a final `Refused(BoxDependent)` is logged as the drive's bisection
cue (`wire.rs`, after `unlogged("F30")`), and only an upper bound's
station-pair proof produces it. A lower bound whose cells cannot
separate over a wide box refuses `budget` instead: blocks over
`gap ±0.05` with `≥ 0.3` (true everywhere, min 0.35) refuse `budget`
with 16 candidates, while the same bound over `±0.0016` Holds with 0.
Through the drive, with only `≥ 0.3` in the document, there is one
certified leaf, refused, and no bisection. A band whose lower refusal
outranks the upper's `BoxDependent` does the same.

Sound — the leaf reports truthfully — but a plain `≥ c` over a
macroscopic box (E12's case) never gets narrowed. Related, and merged below:
`a-lower-bounds-violated-over-a-box-is-existential-but-priced-as-the-leaf`.
(DOORS orchestrator)

- 2026-11-02 — moved from CLEARTAIL to CLEAR when CLEARTAIL merged back into CLEAR (the budget rule now counts P0/P1 only); id and body unchanged.

## Merged from a-lower-bounds-violated-over-a-box-is-existential-but-priced-as-the-leaf

A lower bound's `Violated` over a box holds one pair at one point, the
leaf's midpoint, yet `ClearanceMass::price`
(`crates/editor-core/src/clearance.rs`) puts the leaf's whole mass in the
`violated` column. A value assertion's `Violated` is true of every point
of its box, so a report that sums both adds unlike things. The same fix
answers it: a drive that bisects a box-dependent lower bound, as it does
an upper one, prices only leaves whose `Violated` holds throughout.

## Evidence: a pin in its bore (2026-12-26, DEMOS)

The tour's `chain::joint` (`demos/tour/src/chain.rs`): a pin of radius 0.80 mm
in a bore of radius 0.85 mm, each ±0.01 mm, so the gap is 0.05 mm as drawn and
at least 0.03 mm over the box. Default ε, `ci-tour` profile, one leaf:

| seats | claim | over the box |
|---|---|---|
| the two walls | at least 0.03 mm | Holds, one cell pair, about 1.5 s |
| the two walls | at least 0.05 mm (fails over part of the box) | refuses, 65,536 pairs, 90 s |
| the two bodies | at least 0.001 mm | Holds, 18 pairs, 2.4 s |
| the two bodies | at least 0.02 mm (true everywhere) | refuses, 65,536 pairs, 35 s |

At the drawn sizes both seatings answer at once.

Three things narrow the bodies' refusal down:

- **Bisecting would answer it.** Over a tenth of the tolerances the bodies hold
  a claim of 0.04 mm in 18 pairs, 3.3 s. So it is this row's missing cue, and
  not a pair that no box decides.
- **It is not the flush caps.** The table's pin was as long as its link is
  thick. With a pin standing 2 mm proud on both sides the bodies still refuse
  0.02 mm at the full tolerances, after 65,536 pairs and 42 s.
- The first undecided pair names one face of each body. Which two they are was
  not traced.

So the sentence a person would write, "the pin clears the link", is the one
that does not certify, and the scene seats the two walls instead.

The refusal is also what a claim gets that fails over part of a box: 0.045 mm,
over a bore that may come out up to 0.02 mm small, spends the budget too, 88 s.
Over a leaf where it fails throughout, the answer is a violation at once.
