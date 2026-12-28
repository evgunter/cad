---
id: a-pair-off-a-nets-first-period-escalates-parallel-at-an-enclosure-in-one-order
kind: issue
title: A pair drawn off a closed net's first period escalates the crossing's parallel row at an enclosure at a tight ε, in one argument order and not the other
status: open
opened: 2026-12-28
priority: P3
cost: M
---



Found while pinning `a-face-whose-side-lies-on-a-whole-walls-seam-refuses-as-touching`, on its branch `charttail/a-wall-is-a-slab`.

## What it reaches

On `closed_net(true)` (`crates/topo/src/chart_region.rs`, `inf_arms`: a spline net closed in `u`, period 1) lifted to `Interval` (`fixture_at(Embed)`), at ε 1e-12 (`Band::linear_at(Tol::witness(), 1e-12)`), two rectangles that are no walls, read by `overlap_of_uv` with no witness:

| A | B | A, B | B, A |
|---|---|---|---|
| `[0.5, 1.5] × [0.2, 0.6]` | `[1.0, 1.25] × [0.3, 0.5]` | `PositiveArea` | `Escalated`, `ChartRegionRead::Parallel`, margin ±1.096e-12 |
| `[0.75, 1.5] × [0.2, 0.6]` | the same | `Escalated`, `Parallel` | — |
| `[1.5, 2.5] × [0.2, 0.6]` | `[2.0, 2.25] × [0.3, 0.5]` | `Escalated`, `Parallel` | — |
| `[-0.25, 0.5] × [0.2, 0.6]` | `[0.0, 0.25] × [0.3, 0.5]` | `PositiveArea` | `PositiveArea` |

B lies inside A, its sides a quarter of a period clear of A's, so every pair shares an area. At `f64`, and at ε default at `Interval`, all answer.

It is a refusal, never a wrong answer. Two things look off: the same pair answers in one order and escalates in the other, though `proper_crossings`' doc claims each row is symmetric in its arguments; and the escalation grows with how far from zero the pair is drawn, so a copy a period on (the seam gate's) reads worse than the same pair drawn on the first period.

## Likely why

`ScaledFace::build` metres each vertex as `arm · x`, and at `Interval` the arm is an enclosure, so the width of a metred coordinate grows with `|x|`. Two edges on one coordinate line then differ by an enclosure of that width rather than by zero, and the transversality determinant of two exactly parallel edges (`ChartRegionRead::Parallel`, `over_lever(perp_dot(r, s), min(|r|, |s|))`) straddles zero by about the long edge's length over the short one's times that width. Which edge pair the walk reaches first may depend on the order. Not traced further.

## What could read it

- Metre a pair relative to a point of its own window (subtract the window's corner before scaling), so the widths do not grow with where the pair is drawn.
- Read whether two edges lie on coordinate lines from `FaceUv::first_row` (structure), and not from their metred determinant.

The seam fuzzer met it through the wall's slab, which is drawn longer than the wall: `chart_region::seam_fuzz::on_a_net_closed_in_u` at `CAD_FUZZ_SEED=0x93836e512625291a CAD_FUZZ_EFFORT=200`, A on cells `[(33, 43), (47, 6)]`, B the whole wall `[(0, 64), (49, 11)]`, `Interval`, ε 1e-12: the slab escalated `Parallel` (±1.06e-12) where the pair as drawn answers. `slab_or_drawn` reads the pair as drawn where the slab refuses, so that pair answers.

`a_face_on_a_walls_seam_is_read_against_the_wall_as_a_slab_at_every_eps` (slow set) accepts a refusal on a net at `Interval` past ε default for this reason, and names this row.
