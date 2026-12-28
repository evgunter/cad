---
id: a-cut-of-a-loft-takes-one-to-three-seconds-with-no-one-step-that-stands-out
kind: issue
title: A cut of a small loft takes 0.6 to 3.2 seconds at opt-level 1, and no one step stands out
status: open
opened: 2026-12-25
priority: P2
cost: M
---


Measured while cutting down a slow test of PR 10682, at eps 1e-9 and `f64`, in
a probe at opt-level 1 on one cloud container: one run of each, no repeats.

**The body.** The loft of three squares of half-width 1, 1.4 and 1 at z -1, 0
and 1, degree 2; then the same less three boxes that make a U-shaped pocket in
one spline wall. Cut at z = 0.07, level and at normal (0.1, 0.05, 1).

| step | seconds |
|---|---|
| cut the plain loft, level / tilted | 0.6 / 1.4 |
| each subtract of a box | 1.6, 1.6, 1.7 |
| cut the pocketed loft, level / tilted | 2.4 / 3.2 |
| check a half at rest | 0.1 to 0.6 |
| its volume to 1e-4 m of its boundary | 0.1 to 0.2 |

In the test build, whose own crates are unoptimised, the pocketed row takes
118 s in all
(`a_split_reads_which_piece_of_a_ring_holds_the_outer_loop::a_spline_walls_ring_crossed_four_times_splits`).

**Not traced.** 68 stack samples of the test spread over the subtracts (33), the
split (15), and the check at rest (8), and named no one reader.

**A round loft costs ten times that, wherever it is cut** (2026-12-28, main
0a429e6f53a, eps 1e-9, a test build with the kernel at its own opt-level). The
degree-2 loft of four circles, radii 1, 1.4, 1.4, 1 at z 0 to 3, less a brick
that ends level at z, and met with it:

| z | seconds, less / met |
|---|---|
| 0.7 | 16 / 23 |
| 1.4 | 21 / 19 |
| 1.6 | 16 / 17 |
| 1.5, its knot, and 10·eps past it | 24 / 26 |

The volume of each half is 2 to 3 s of it. So a cut near the knot is dear
because every cut of this loft is.

**Done** when what the seconds are spent on is named, with a row for whatever
is asked twice.
