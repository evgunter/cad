---
id: two-skew-lines-that-both-stop-short-meet-at-ends-past-two-eps
kind: issue
title: two skew lines that both stop just short of their crossing meet at ends more than 2ε apart, past the bound that the rows state
status: open
opened: 2026-12-29
priority: P3
cost: E
---


**A row on main fails for some seeds.**
`every_reading_of_two_lines_holds_of_the_segments`
(`crates/geom-brep/src/curve_pair/lines_beside_rows.rs`) failed on PR 12209's
gate, whose diff does not touch the reading of two lines. Replay:
`CAD_FUZZ_SEED=0xc2ae322af0a75f4d CAD_FUZZ_EFFORT=1`.

**The pose** ("an L", `ε` 1e-6, `K` 10): the lines pass each other at
0.625 ε, at a sine of 0.417, and each segment stops short of its closest point,
by 0.958 ε and 0.992 ε. The two ends are 2.005 ε apart, and the reader answers
that they meet at their ends. The row allows 2.002 ε.

**What I take the cause to be** (by the numbers, the code not traced): the
row's bound, "a meeting at an end is at segments within 2ε", counts the two
stretches along the lines and leaves out the gap across them. Two ends that
stand within `ε` of their closest points, on lines `g` apart, can be
`√((2ε)² + g²)` apart, so up to `√5 ε` = 2.24 ε where `g` is `ε`.

**What closes it**: either the bound in the row and in the end rule's docs
(`span`) says so, if a meeting that loose is what the callers can take, or the
reader refuses it. The pose is then a row of its own.
