---
id: a-ball-less-a-rod-by-its-pole-runs-out-of-pairs-turned-off-the-axes
kind: issue
title: A ball less a rod a millionth short of its pole is embedded as built and runs out of cell pairs once it is turned
status: open
opened: 2026-12-28
priority: P2
cost: M
refs: [a-curve-by-a-pole-is-read-as-a-graph-in-pieces-longer-than-the-cell]
---


## Finding

From the review of PR 12036, measured again on its branch with main of
2026-12-28. The ball of radius 0.3 less the rod of radius 0.1 whose wall stands
short of the ball's pole (`crates/mesh/tests/a_section_by_a_pole_is_embedded.rs`),
asked as the at-rest gate asks it (f64, ε 1e-9, depth 40, 65,536 cell pairs),
as built and with both operands turned 0.9 rad about (1, 2, 3) and moved by
(0.3, −0.7, 1.1) before the op:

| short by | pose | with PR 12036 | main's reading |
|---|---|---|---|
| 1e-6 | as built | embedded, 21,394 splits | refused, 65,530 |
| 1e-6 | turned | refused, 65,530 splits | refused, 65,530 |
| 3e-6 | as built | embedded, 14,665 splits | not asked |
| 3e-6 | turned | refused, 65,530 splits | not asked |

Each refusal is `Budget`, the ball against a wall of the rod. The review found the
union of the same two operands embedded in that pose.

So PR 12036 takes nothing away here, and what it mends as built is not enough
once the body is turned.

## Not known

Which reading fails in the turned pose. The ball's chart turns with its frame
under a rigid motion, so the section passes the pole as it did; what differs is
how the enclosures sit in the world's axes. That is a guess and was not traced.
