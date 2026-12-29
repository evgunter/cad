---
id: check-9s-loop-arm-costs-a-long-screws-check-half-as-much-again
kind: issue
title: check 9's loop arm adds a fifth to two thirds to tier 3 on a screw thread, whose helices it reads in dozens of parts
status: open
opened: 2026-12-29
priority: P3
---

## Finding

Tier 3 alone, a release build on a hosted runner, the least of four runs each
in turn (run 52483560419), ms, before the loop arm read curved faces and
after:

| body | f64 | `Interval` |
|---|---|---|
| M6 thread, 2 turns | 13.6 / 16.5 (+21 %) | 151 / 181 (+20 %) |
| M6 thread, 12 turns | 30.4 / 50.6 (+66 %) | 539 / 801 (+49 %) |
| spring, 6 turns | 51.6 / 61.3 (+19 %) | 863 / 994 (+15 %) |

The bodies with no screw in that run are within 2.5 %.

A thread's helix is a spline edge of some twelve turns. It is cut into 25 to
70 parts that run on, each with its own box, and the loop arm asks every pair
of parts whose boxes meet (`crates/topo/src/loop_crossing.rs`). A part is read
once for the edge's two faces and its box is kept, so what is left is the
boxes themselves and the pairs beside the corners.

## What a fix needs

A cheaper box for a short part of a long spline, or a helix kept as a carrier
of its own, whose turns are apart in closed form.
