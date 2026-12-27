---
id: a-walks-polish-step-is-metred-where-it-starts-and-can-land-far-from-its-pieces
kind: issue
title: A walk's polish step is metred at the speed where it starts, and can land centimetres from the pieces it began in
status: open
opened: 2026-12-25
priority: P2
cost: M
---

Found by the second review of PR 11002, and measured again on that PR's head with PR 11050 in it.

A stop of the curve-pair walk polishes from the middles of its two pieces, and takes a step only while it moves the
pair less than sixteen times what the pieces and their gap can span (`curve_pair/walk.rs` `step_taken`, asked by
`polish.rs` `pair_held`). The step's metres are its parameters times the carriers' speeds **where it starts**. A spline
whose speed grows along the step goes further than that says, and four steps add up.

On 2,000 drawn pairs of a line and a creased spline (family 2 of `second_draws.rs` on `review/walk-answers-second`,
draws 100,000 to 102,000, 1e-9, both orders), 45,039 of 1,522,756 stops ended more than sixteen of their own sizes
away. Draw 101530 has pieces about a micrometre long whose pair lands 3.9 mm off, and draw 101911 has one 14 cm off.
Of the 522 readings with a stop more than 0.1 mm off, 476 refuse and 46 answer.

**Nothing is lost by it.** Where a pair ends is read, and one that left its pieces does not stand for them (`strayed`):
they are cut finer. What it costs is the work, and an answer wherever a step that stayed would have found the pair.

**Wanted:** the step metred by what the pair moved, or by the carrier's greatest speed over the run it crosses, and the
draws' answers and time compared with today's.
