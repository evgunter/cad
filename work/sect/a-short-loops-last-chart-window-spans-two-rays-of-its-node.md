---
id: a-short-loops-last-chart-window-spans-two-rays-of-its-node
kind: issue
title: A short loop through a node on a spline wall refuses, its tube's last chart window wider than one ray's sector
status: open
opened: 2026-12-28
priority: P2
cost: M
---

Found by a reviewer of PR 11224 (seeds 21 and 108 of kind 7 in
`review-11224-r1/sixth/nodes_main.rs`, branch `sect/review-11224-r1` at
e0a0bbff6). Main carries both, so the PR left it.

## What

The plane `z = 0` against `z = a(y² − s²x²(1 − x/m))` on `|x|, |y| ≤ 1`, at ε
1e-6, refuses as `NurbsSectionRead::NodeRay`:

| seed | `s` | `m` | `a` | main's distance off, in ε |
|---|---|---|---|---|
| 21 | 0.849 | 0.1205 | 0.467 | 0.22 |
| 27 | 1.974 | 0.1797 | 0.958 | 0.11 |
| 108 | 0.604 | 0.0358 | 0.993 | 0.31 |

Seeds 14, 50 and 101 refuse the same way, and main carries those past ε (1.4,
2.2 and 6.8).

## Cause

An arc's ray at a node is the one whose sector holds the last window of its
chart tube before the node's box (`ray_at` and `named_ray`,
`crates/geom-brep/src/pair_section/spline_implicit.rs`). The window is padded by
the tube's rung. At seed 21 the rung that certified is 0.0142, and pads `v` by
0.0052, where the window stands 0.0017 to 0.0024 from the node in `u` (both over
a chart of side 1): it reaches across the line between two rays, and no sector
holds it. `listed` answers the refusal by asking for shorter spans (`Whole::finer`).
Four rounds take the arc from 79 controls to 128 and leave the window where it
was, since neither the rung nor the node's box follows the spans. Then nothing
is left to halve and the refusal stands.

Read off seeds 14, 21, 27 and 108. Why main's window is narrow enough was not read.

## Cure proposed

Ask the certificate for a narrower rung where a node's ray is what refuses, as
shorter spans are asked for now.

## Done when

Seeds 21, 27 and 108 are carried within ε, with a row in
`pair_section/spline_implicit/node_rows.rs`.
