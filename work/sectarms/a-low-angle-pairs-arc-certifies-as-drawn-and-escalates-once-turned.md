---
id: a-low-angle-pairs-arc-certifies-as-drawn-and-escalates-once-turned
kind: issue
title: Two spline walls crossing at a low angle section where they are drawn and refuse CertificateEscalated once turned
status: open
opened: 2026-12-26
priority: P0
cost: M
refs: [a-spline-pair-turned-off-the-axes-runs-out-of-search-cells]
---

Two spline walls that cross at a low angle read their section where they are
drawn and refuse it once both are turned together:
`SsiError::CertificateEscalated { limb: Tube, .. }`. The refusal is typed and
nothing wrong is built. It is P0 because the answer turns on how the pair is
placed: a boolean that builds where a part was drawn refuses where the part
is used (`[tolerance.residuals]`).

## Measured

At 1e-9, `Section::all`, each pose as drawn, turned 45° about `y`, and turned
0.7 rad about `(0.3, −0.5, 0.81)`. The refusal is the same whichever boxes
the search's exclusion reads, so it is not the search's.

| pose | as drawn | 45° | 0.7 rad |
|---|---|---|---|
| the bulged wall `y = 1.15 − 0.15·(z − 1)²` against the same wall leaning by 1e-2 along `x` | one arc | refuses | refuses |
| the same, leaning by 1e-3 | one arc | refuses | refuses |
| a wall bulged by 0.4 over 2 m, against a longer copy of itself turned 5° about `x` | one arc | refuses | one arc |
| the same, turned 5° about `(1, 0.35, 0.6)` | one arc | refuses | refuses |

At a lean of 3e-2 and at 20° and up all three placements read alike.

## Where to look

*By reading, not traced.* Limb 3 proves the arc single by the sign of
`ssi::four::graph_margin`, a determinant of `F`'s Jacobian. Its entries are
enclosed along the world's axes (`PairBoxes::jacobian`), so the width of the
determinant turns on how the walls stand to them. Read along the pair's own
directions (`ssi::own_frames`) it would turn on the pair alone. The trace
comes first: which reading escalates, over which box, and how wide it is in
each placement.

An ordinary pair pays for the same thing in cells. Of the 49 pairs that read in
each of five placements at 1e-9, crossing at 0.25 to 1.5 rad, 21 take more than a
quarter more cells in one placement than in another: up to 4.1 times at 1e-9,
5.7 at 1e-6 and 4.4 at 1.37e-12. In the four traced, the count moves with the
arc's tube, which halves once or twice by placement (PR 11574's review).
