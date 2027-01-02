---
id: a-pair-off-a-nets-first-period-escalates-parallel-at-an-enclosure-at-a-tight-eps
kind: issue
title: A pair drawn off a closed net's first period escalates the crossing's parallel row at an enclosure at a tight ε, where the same pair a period back answers
status: open
opened: 2026-12-28
priority: P3
cost: M
---



Found while pinning `a-face-whose-side-lies-on-a-whole-walls-seam-refuses-as-touching`, on its branch `charttail/a-wall-is-a-slab`.

## What it reaches

On `closed_net(true)` (`crates/topo/src/chart_region.rs`, `inf_arms`: a spline net closed in `u`, period 1) lifted to `Interval` (`fixture_at(Embed)`), at ε 1e-12 (`Band::linear_at(Tol::witness(), 1e-12)`), read by `overlap_of_uv` with no witness:

| A | B | A, B | B, A |
|---|---|---|---|
| `[0.5, 1.5] × [0.2, 0.6]` | `[1.0, 1.25] × [0.3, 0.5]` | `PositiveArea` | `Escalated`, `ChartRegionRead::Parallel`, margin ±1.167e-12 |
| `[0.75, 1.5] × [0.2, 0.6]` | the same | `Escalated`, `Parallel`, ±1.096e-12 | the same |
| `[1.5, 2.5] × [0.2, 0.6]` | `[2.0, 2.25] × [0.3, 0.5]` | `Escalated`, `Parallel`, ±1.993e-12 | the same |
| `[-0.25, 0.5] × [0.2, 0.6]` | `[0.0, 0.25] × [0.3, 0.5]` | `PositiveArea` | `PositiveArea` |

B lies inside A, its sides a quarter of a period clear of A's, so every pair shares an area. At `f64`, and at ε default at `Interval`, all answer. In rows 1 and 3, A is one period wide, so it is a whole wall and is read against B as its slab (`as_slab`, `slab_or_drawn`). In rows 2 and 4 neither face is a wall, and the walk reads the pair as drawn. Row 4 is row 2 moved back a period.

It is a refusal, never a wrong answer. What stands is this: with no wall in it, a pair drawn off the first period escalates `Parallel` in both orders (row 2), where the same pair drawn on the first period answers (row 4). The escalation grows with how far from zero the pair is drawn, so a copy a period on (the seam gate's) reads worse than the same pair drawn on the first period.

The order asymmetry of row 1 belongs to `slab_or_drawn`, and not to the walk. The slab is drawn round the other face's copy, and which copy the seam gate gives differs by order, so the slab is drawn at other coordinates in each. With the slab switched off (a local mutant in the review of PR 11977), row 1 escalates `Parallel` in both orders. Nothing here shows a row of `proper_crossings` to read its arguments asymmetrically.

## Likely why

`ScaledFace::build` metres each vertex as `arm · x`, and at `Interval` the arm is an enclosure, so the width of a metred coordinate grows with `|x|`. Two edges on one coordinate line then differ by an enclosure of that width rather than by zero, and the transversality determinant of two exactly parallel edges (`ChartRegionRead::Parallel`, `over_lever(perp_dot(r, s), min(|r|, |s|))`) straddles zero by about the long edge's length over the short one's times that width. Not traced further.

## What could read it

- Metre a pair relative to a point of its own window (subtract the window's corner before scaling), so the widths do not grow with where the pair is drawn.
- Read whether two edges lie on coordinate lines from `FaceUv::first_row` (structure), and not from their metred determinant.

## What closing it does not settle

Closing this row does not let `slab_or_drawn`'s fallback to the reading as drawn go. The fallback also answers at `f64`, with no enclosure: a face short of a period by 1.5ε at the greatest arm, with a whole wall's rims, refuses `TouchingBoundary` against the whole wall's slab and shares an area with it as drawn (`chart_region::inf_arms::a_pair_the_slab_leaves_undecided_is_read_as_drawn`, on a cone, a torus and a net closed both ways).

## Where it was met

The seam fuzzer met it through the wall's slab, which is drawn longer than the wall. That was `chart_region::seam_fuzz::on_a_net_closed_in_u` at `CAD_FUZZ_SEED=0x93836e512625291a CAD_FUZZ_EFFORT=200`: A on cells `[(33, 43), (47, 6)]`, hairs `[(-1, 0), (-1, 0)]`, and B the whole wall on `[(0, 64), (49, 11)]`, hairs `[(0, 1), (-1, 0)]`, at `Interval` and ε 1e-12. The slab escalated `Parallel` (±1.06e-12) where the pair as drawn answers. `slab_or_drawn` reads the pair as drawn where the slab refuses, so that pair answers. It is pinned as `chart_region::seam_fuzz::a_pair_whose_slab_escalates_on_a_net_is_read_as_drawn`.

`a_face_on_a_walls_seam_is_read_against_the_wall_as_a_slab_at_every_eps` (slow set) accepts a refusal on a net at `Interval` past ε default for this reason, and names this row.

## 2027-01-02, at the least ε (IMPORTGATE)

On main `00023a7daf5` and alike on `f4e1aa9ab2c`, the main before PR 12424, `a_face_on_a_walls_seam_is_read_against_the_wall_as_a_slab_at_every_eps`
is red: a net closed both ways, to the seam, escalates `Parallel` at `Interval`, ±1.79e-12.
It is the refusal that the test allows a net past its first ε (`net && k > 0`), and at this
run the first ε is itself the least. The allowance would have to ask how tight ε is, and
not where it stands in the list.
