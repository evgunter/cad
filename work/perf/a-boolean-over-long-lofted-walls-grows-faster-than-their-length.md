---
id: a-boolean-over-long-lofted-walls-grows-faster-than-their-length
kind: issue
title: Cutting a lofted helical groove takes 50 s for one turn, 381 s for three and over an hour for ten, and a finish or a volume of the result is as dear
status: open
opened: 2026-12-23
priority: P2
cost: M
refs: [a-thread-cannot-be-authored, a-chain-of-cuts-re-checks-the-whole-body-at-every-cut]
---

Found by NEWVERBS's thread probe, 2026-12-23. The harness is
`crates/pncad/examples/thread_probe.rs` on branch `newverbs/thread-probe`
at fbcf956ce6, with every raw output beside it. The part is authored in
metres: a rod of radius 3 mm, a V groove of pitch 1 mm and depth 0.613 mm,
ε 1e-9, release build, debug assertions off.

## What

A lofted tool of 16 stations a turn, with both ends inside the rod. Wall
time on a loaded machine (load 5 to 20 on 4 cores), so perhaps twice too
high.

| turns | subtract | `finish` of the result | volume |
|---|---|---|---|
| 1/4 | 4.5 s | 1.0 s | 0.6 s |
| 1/2 | 17 s | 7 s | 5 s |
| 1 | 50 s | 20 s | 16 s |
| 2 | 151 s | not timed | not timed |
| 3 | 381 s | 209 s | 290 s |
| 10, at 8 stations a turn | 3,854 s | not run | not run |

The subtract grows about as turns^1.8, over four walls whatever the
length: the face count is constant and the spline data grows. Meshing the
three-turn result at 0.01 mm takes 0.22 s. Where the time goes was not
profiled.

A thread will not depend on this lane if its walls are read as a screw
(`a-thread-cannot-be-authored`). A spring, a horn or a duct will.

(2026-12-24, CANAL) Measure it again before anyone profiles it. A volume
reading collapsed the whole net of a spline wall at each node, so it grew as
the spans times the rows, which is this row's shape
(`work/canal/a-fitted-faces-volume-takes-minutes.md`). PRs 10212 and
10443 took that out of every spline wall's reading, polynomial and rational.

## Done when

The cost is profiled and grows about as the walls' length, or this row
says why it cannot.
