---
id: a-fillet-turn-at-the-chamfers-band-runs-out-of-depth-at-1e-12-at-rest
kind: issue
title: A fillet turn at the chamfer's band refuses at rest at ε 1e-12, on the walk's depth budget
status: closed
opened: 2026-12-20
priority: P2
cost: E
closed: 2026-12-24
---

## Finding

`sweep::all band_turn_overrun_fillet::a_fillet_turn_builds_at_the_chamfers_band_and_escalates_in_its_own`
(`crates/sweep/tests/band_turn_overrun_fillet.rs:1131`, "the leaning prism
in band builds its overrun") is red at ε 1e-12 in PR 9561's CI on head `a666bdfbe3` (run 50244822523), `test (kernel)`
job 154966698003. The blended body is refused at its finish: "whether the
boundary meets itself is undecided: a cell pair was split 40 times, the
depth budget".

It is gate-carried. It fails identically on gate `10dca666b7` at 1e-12
(run locally, `--profile ci`, its own target directory), before main's
merge. At the default ε and at 1e-6 it passes on gate `10d5a6fd18` (after PR 9561's merge of main `2c4601fa37`). There the at-rest
gate hands a stalled share-nothing bracket back to the walk
(`clearance::AtStall::Walks`;
`work/embedgate/main-s-share-nothing-bracket-refuses-band-gap-inside-the-gates-at-rest-question-on-two-valid-bodies.md`),
and the walk certifies the pair.

## Fix

Trace the pair whose cells reach the depth floor at 1e-12, then certify
it or move the pin to the refusal with the row that owns that pair.

## Closed (2026-12-24)

The row passes at ε 1e-9, 1e-6 and 1e-12 on the gate's tip `be8ea023f5`, and on the older tip `50f58971d5`, with PR 10274's splits past the depth floor allowed or not. What freed it was not traced. The pair was not traced either, since nothing is refused any more.
