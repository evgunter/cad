---
id: a-bore-rim-beside-a-kiss-takes-minutes-to-answer
kind: issue
title: A bore's rim beside a coaxial kiss takes minutes to answer, and took seconds
status: closed
opened: 2026-12-26
closed: 2026-12-26
---


Found by the fix pass of PR 10471.
`sweep::all a_coaxial_kiss_along_a_circle::a_bore_rim_beside_the_circle_refuses_within_the_strip`
(`crates/sweep/tests/a_coaxial_kiss_along_a_circle.rs`) is listed at
4.68 s in `.config/nextest.toml`. Run locally on clean main `555d7779d8`,
debug build, default ε, it passes in 320 s; on the PR's branch, in 262 s,
302 s and 311 s at ε 1e-6, 1e-9 and 1.37e-12. Its neighbours that the list
names at 2 to 5 s still take 1 to 4 s in the same runs, so this is the
pose and not the machine. Two more rows of the file rose less:
`a_notch_above_the_balls_equator_subtracts_through_the_nary_fold`, 4.16 s
to 36 s, and `a_touch_along_the_circle_unions_through_the_nary_fold`,
2.46 s to 13 s.

Not traced: which merge raised it, or which of the row's five offsets
takes the time.

## Closed (GREEN, lane B, round 11)

Bisected locally by the row's time to SECTARMS's PR 10298 (`5d6412375d3`, "The interior-loop guard asks two implicit faces too"): 1.5 s just before it, 77 s at it. The row still passes. Held, not pinned, on SECTARMS's `the-bore-rim-beside-a-kiss-takes-a-minute-since-the-two-implicit-faces-guard` (P2). None of it traces to nearpoint.
