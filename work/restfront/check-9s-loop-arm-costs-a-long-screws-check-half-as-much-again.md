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
in turn (run 52651552505), ms, before the loop arm read curved faces and
after:

| body | f64 | `Interval` |
|---|---|---|
| M6 thread, 2 turns | 15.2 / 18.1 (+19 %) | 164 / 198 (+21 %) |
| M6 thread, 12 turns | 35.1 / 56.3 (+60 %) | 584 / 865 (+48 %) |
| spring, 6 turns | 56.0 / 66.3 (+18 %) | 905 / 1052 (+16 %) |

The bodies with no screw in that run are within 5 %.

A thread's helix is a spline edge of some twelve turns. It is cut into 25 to
70 parts that run on, each with its own box, and the loop arm asks every pair
of parts whose boxes meet (`crates/topo/src/loop_crossing.rs`). On the
12-turn thread the arm's time divides so (a profile of one check, 50 ms):

| | ms |
|---|---|
| cutting the edges into parts and boxing them | 20 |
| parts of two edges asked apart, 17 of it building their nets | 19 |
| parts beside each other on one edge | 9 |
| pairs at a corner | 1.5 |

A part's first and last knot span are found by bisection
(`crates/geom-brep/src/curve_pair/apart.rs`), which moved these ratios by
three points at most.

## What a fix needs

- **A part's net is built again for every pair that asks it.** Kept beside the
  part's box it would be built once. The search takes its spans by value
  (`Span` is `Copy`), so the net has to come in through `apart_past_ends`.
- A cheaper box for a short part of a long spline, or a helix kept as a carrier
  of its own, whose turns are apart in closed form.
