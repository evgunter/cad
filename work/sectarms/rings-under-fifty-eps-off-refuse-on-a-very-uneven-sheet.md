---
id: rings-under-fifty-eps-off-refuse-on-a-very-uneven-sheet
kind: issue
title: Loops 10 to 50 ε apart refuse as not shown apart on a spline sheet whose speeds vary 60 times
status: open
opened: 2026-12-26
priority: P2
---


Found by the review of PR 10992, measured again on its fix (ε 1e-9, true gaps
by an independent reading). The sheet is flat and square everywhere, degree 2
both ways, with the control grid `x = -6, -5.8, 6` by `y = -6, 5.8, 6`: its
speeds vary from 0.4 to 23.6 along each axis. Of 72 poses 20 to 1000 ε apart
60 clear, against 6 before that PR. What still refuses as
`LoopsNotShownApart`:

| pose | gap | time |
|---|---|---|
| a ring beside a side of the outline where one speed is least | 20 and 50 ε | 0.6 s |
| two rings side by side along `v` | 20 ε | 0.6 s |
| a long thin ring by the outline | 20 ε | 0.6 s |
| two bowed arcs side by side | 15 to 764 ε | 5 s |

The first three are the skew charge, at least in part
(`a-square-spline-chart-with-uneven-speeds-is-charged-as-skewed`): the sheet
is square and is charged as skewed even over a small window beside its slow
side. The arcs spend `PAIR_VISITS` (`crates/topo/src/spline_trim/loops.rs`):
each has to be halved until a strip parts it from the other, and every halving
that the whole chart's arms ask for is one more. No cause is traced past that.

Arcs whose chart gap is 300 ε, 2750 ε on the wall, refuse too. On the sheet
`-6, -4, 6` by `-6, 3, 6`, speeds varying 5 times, arcs 28 to 95 ε apart refuse
and arcs 142 ε apart clear.

Done when the first three clear and a row holds one of them, and the arcs
clear or their cause is written here.
