---
id: main-red-the-partial-washers-latitude-count-reads-509-where-497-is-pinned
kind: issue
title: main red: the partial washer's latitude counts read 509 / 872 where 497 / 872 are pinned
status: closed
opened: 2026-12-24
closed: 2026-12-24
priority: P2
cost: E
refs: [10346]
---

`sweep`'s
`a_sweep_keeps_the_frame_it_is_handed::a_revolves_latitude_identity_is_symbolic_without_a_registration`
(slow set): "the partial washer" reads `(true, 509, 872)` against its pin
`(true, 497, 872)`, 12 more symbolic decisions. The full washer's half
passes.

Found by PR 10292's lane, which changes the revolve's admission: with
main's own `crates/sweep` in place of the branch's (main at
`c572201695`), the row reads the same, so the move is main's. PR 10323,
which was in that main, changes nothing under `crates/sweep`.

Not bisected. The pin's doc (`crates/sweep/tests/a_sweep_keeps_the_frame_it_is_handed.rs`)
gives each earlier move with its cause, so a re-pin owes one more such
sentence.

## Closed

PR 10346 moved it: its base `0fb8928957` reads 497 and its merge
`d87b462692` reads 509. The partial washer asks 12 times whether a line
lies on a plane. Limb 2 asked each at a free parameter, one decision
(`HullSup`, 16 to 4), and now its two ends are asked (`LineEnd`, 24). No
other question's count moves, and all are theorems. Re-pinned, with the
cause in the pin's doc. The row is in the slow set, which that PR's lane did
not run.
