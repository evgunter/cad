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
