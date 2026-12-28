---
id: which-lines-of-an-operand-need-parting-is-asked-before-the-first-run
kind: issue
title: A boolean is run whole, and then again, to learn which lines of one operand have to be parted
status: open
opened: 2026-12-28
priority: P2
cost: M
design: true
---

**What happens.** Two edges of one operand that run along each other in a face of the other, and share
no vertex, are parted at each other's ends only once the operation's own gate has refused the result
that it built with them whole (`crates/topo/src/boolean/ops.rs`, `boolean_door`). So such an
operation is run whole twice, and the first run is thrown away.

**What it costs.** One long wedge beside n short ones on one line, united, cut from a slab. `f64`, one
timing each, a dev build:

| n | first run | both runs | ratio |
|---|---|---|---|
| 5 | 17 ms | 56 ms | 3.2 |
| 20 | 162 ms | 623 ms | 3.8 |
| 40 | 0.75 s | 2.97 s | 4.0 |
| 80 | 4.1 s | 16.5 s | 4.0 |

The parting itself is no part of it: 0.10 s of the 16.5 at n = 80. The second run is the dearer one,
as the parted body has more cells (821 edges in the result), and a gate asked beforehand saves the
first run and not the second.

**What is known.** To part always is no answer: it lost 144 results that `main` builds over drawn
operations, most of them for pieces of 12 ε. The reduction holds, before the join, every two edges
that lie on one line in one face and share no vertex (`boolean/reduce.rs`, `part_in_face`).
Which of those the sheets will pair wrongly on is what the gate reads from the finished result.

**The question.** Whether that can be read from the sheets of the two edges and the face, before the
join, and so be asked of each pair by itself.

**Done when** the pairs that need parting are chosen before the first run, with nothing lost that
builds today, or the row says why they cannot be.
