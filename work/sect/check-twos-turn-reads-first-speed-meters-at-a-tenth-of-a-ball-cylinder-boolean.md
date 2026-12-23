---
id: check-twos-turn-reads-first-speed-meters-at-a-tenth-of-a-ball-cylinder-boolean
kind: issue
title: The edge door's check 2 (decide_turn) spends about a tenth of a ball × cylinder boolean, mostly first speed-meter computes, beyond the clone recomputes NURBS owns
status: closed
closed: 2026-12-23
opened: 2026-11-21
priority: P1
cost: M
---


Filed by SECT's orchestrator, 2026-11-21, from the re-profile on
`a-ball-and-cylinder-boolean-costs-seconds-per-op-in-an-optimized-build`
(its 2026-11-21 section, PR 7285): in ball ∪ rod the edge door's check 2
(`decide_turn`) is 13 % of the op, 142 calls, 0.25 s, with `speed_pieces`
11 % of it; across the op `speed_pieces` is 15 % (28 computes, 0.46 s).
`work/nurbs/a-curve-cloned-before-its-speed-meters-first-read-computes-them-again.md`
(P3) owns only the clone recomputes (about −0.13 s); the first computes
and the turn's own cost are unowned. Banded P1 as a blocker of that P1
row. Measure first: what the turn reads per call, and whether the first
speed meters can be cheaper or shared with the certificate that already
reads the same carrier.

## 2026-12-23: re-measured, the premise no longer holds as written

`decide_turn` is 79 calls and under 1 ms in ball ∪ rod, on main and with
PRs 9957 and 9707 in: its carriers' speed meters are already held when it
asks. The first computes did not go away. They are 20 lower-bound
computes, about 0.3 s, asked first by rung 3, the chord join, the
projected certificate's parameter rate and the foot search; the upper
bounds and the acceleration are as much again and more. Numbers and
method: the 2026-12-23 section of
`a-ball-and-cylinder-boolean-costs-seconds-per-op-in-an-optimized-build`.

## Closed (2026-12-23): the stage it names is gone

The turn costs under 1 ms. What is left of the row is the meters' own
first computes, 7.2 × 10⁹ of the 36.6 × 10⁹ instructions of ball ∪ rod
with PRs 9957 and 9707 in, inside the stages that ask first. The part of
them that is a value computed again is
`work/nurbs/a-curve-cloned-before-its-speed-meters-first-read-computes-them-again.md`'s, and that row takes this one's place among what
`a-ball-and-cylinder-boolean-costs-seconds-per-op-in-an-optimized-build` waits on. (SECT orchestrator)
