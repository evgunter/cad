---
id: the-speed-reference-misses-a-runner-that-runs-sweep-construction-rows-two-to-three-times-slower
kind: issue
title: The runner speed reference misses a runner that runs sweep construction rows two to three times slower
status: open
opened: 2026-12-15
priority: P2
cost: E
refs: [8359]
---


Found by EMBED's wedge-clears lane on PR 8359, 2026-12-15.

## What

The fast-set time check scales each alone reading by the runner's
reference workload (`scripts/fast_set_alone.py`; the design is in
`a-test-timed-alone-still-reads-the-runners-speed-class`). On one
runner type that scaling misses a whole family of rows.

The PR's kernel job went red on one bar line, on a row whose code
the merge did not change:
`sweep::all self_intersection_proves_injectivity::a_gap_over_a_metre_is_read_in_metres`.
It had been green on the PR's previous head. The two hosted readings:

| head | job | CPU | reference factor | row alone | scaled |
|---|---|---|---|---|---|
| `87bf863360` | 152353212324 (green) | AMD EPYC 9V45 | 0.850 | 0.144 s | 0.169 s |
| `fb8abf6e29` | 152610377167 (red) | Intel Xeon 8573C | 0.930 | 0.322 s | 0.346 s |

- **The row itself did not change.** Locally it reads 0.16–0.18 s on
  both heads and on main, and the walk cuts no cell on any of the
  three.
- **The reference reads the Xeon as faster than the median, and that
  reading is wrong for this family.**
  - Over the 1,714 tests that read over 0.05 s in both kernel logs,
    the Xeon/EPYC ratio has a median of 1.20 and a p90 of 1.38.
  - This row reads 2.45×. It sits in a tail of sweep construction
    rows that ran 2–3× slower on the Xeon, including:
    - `m5_s11_concave_sense`, 2.45×;
    - `transform_nurbs_walls`, 2.2–2.3×;
    - `review_m5_pr10`'s half-turn arc, 2.84×;
    - `bool6_r2`'s rotated top loop, 2.95×;
    - `a_loft_computes_its_walls_in_t` at `Interval`, 2.35×.

The PR moved the row to the slow set (where it still runs) to get
past the bar. Main later added the same entry itself (`1a2afba420`).

## What it asks

Is one reference workload enough when one runner type is slow on a
family of rows and fast on the reference? Some possible answers, none
chosen here:
- a second reference workload shaped like sweep construction, taking
  the larger of the two factors;
- holding a row that sits within a factor of 3 of its bar on the
  fastest class out of the fast set;
- recording the CPU model in the check's output, so a reader can see
  a hardware tail at once.

This is one sighting. Before anything is designed, the next step is
to read how often a kernel job lands on the Xeon 8573C.
