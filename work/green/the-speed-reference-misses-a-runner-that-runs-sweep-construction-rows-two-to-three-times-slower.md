---
id: the-speed-reference-misses-a-runner-that-runs-sweep-construction-rows-two-to-three-times-slower
kind: issue
title: The runner speed reference misses a runner that runs sweep construction rows two to three times slower
status: closed
opened: 2026-12-15
priority: P2
cost: E
refs: [8359]
closed: 2027-01-02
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

## How often the Xeon 8573C comes up (GREEN, lane C, round 19)

Read from the `fast_set_alone` line ("runner factor … on <CPU>") of the last 57
hosted `test (kernel|sweep|app)` jobs of `ci.yml` (2026-12-31 to 2027-01-02); 43
printed one, the rest re-timed nothing:

| CPU | jobs | factors read |
|---|---|---|
| AMD EPYC 9V74 | 11 | 1.000 to 1.290 |
| AMD EPYC 7763 | 11 | 1.225 to 1.240 |
| Intel Xeon 6975P-C | 7 | 0.855 to 0.865 |
| AMD EPYC 9V45 | 6 | 0.775 to 0.910 |
| Intel Xeon Platinum 8573C | 4 | 0.980 to 1.155 |
| Intel Xeon 6973P-C | 3 | 0.815 to 0.930 |
| Intel Xeon Platinum 8370C | 1 | 1.095 |

So about one job in ten lands on the 8573C, and the reference now reads it at or
slower than the median, not faster (0.930 in the sighting above). The family's
tail on that CPU was not measured again.

## Closed (GREEN, lane C, round 19)

Of the three answers above, the third is taken: every verdict of
`scripts/check-fast-set-times.py` now names the runner's CPU beside its factor,
in the annotation and in the step summary, so a red that a hardware tail makes
shows its CPU at once. The second reference workload and a wider margin are not
built; with the 8573C one job in ten and read slower than the median, one more
sighting on it would be the reason to.
