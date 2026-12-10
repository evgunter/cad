---
id: a-strip-middle-is-read-by-no-presentation-so-two-thin-faces-along-one-edge-spend-the-pair-budget
kind: issue
title: A cell holding a thin plane face's two long sides (two line edges with no common end) is read by no presentation, so a thin face along an edge spends the pair budget: the strip arm's rebuild trigger has fired
status: open
opened: 2026-12-10
priority: P1
cost: M
---


## Finding

From EMBEDWALK's residue trace of `embedwalk/budget-refusals-on-valid-bodies-at-the-merged-gate`
(2026-12-10). The harness is the gate's ask carried onto main `e4ad0b1383` as a
log-and-pass hook, with a per-pair trace and `split_ground`'s split reasons
(`embedwalk/residue-trace-probe`, MEASUREMENT ONLY).

`present_plane` (`crates/topo/src/injective.rs`) answers `Unpresented::Local`
for a cell holding two line edges of its face that have no common end
(the `[e1, e2]` arm, `meet(e1, e2)` `None`). A thin face's cell holds both
long sides until it is cut narrower than the face. `split_by` cuts the
metrically longest side, which on a strip is its length, so the walk
halves the strip along its length until the pair budget runs out.

The closed row `embed/a-plane-cell-holding-both-sides-of-a-thin-face-is-read-only-below-its-width`
built a strip arm for this case and removed it, because no measured test
needed it then. It names what would bring the arm back:

> a body with two thin plane faces along one edge, neither with a
> single-edge end within reach of the cells along that edge, which
> refuses with the strip arm off.

The pin of the arm's absence is `injective`'s `a_strip_middle_is_not_read`.
These bodies are what that sentence asks for.

## Witnesses (traced)

- `topo` `a_corner_reads_only_its_own_sectors::generic_corner_six_runs` and
  `topo` `boolean::refusal_routes::offer_rows::tool_on_a_block_corner_tilted_at_its_arm`
  build the same body; their traces match pair for pair. Run 48538232207
  traced every pair, and run 48542494378 sampled the refused pair's
  geometry.
  - Face `5v1` is a strip: window `u ∈ [−5.025, 5.025]`, `v ∈ ±5.02e-4`.
    It shares an edge with `11v3` (window `u ∈ [−10, 1e-7]`, `v ∈ [9, 10]`),
    and they meet at 84.9°.
  - The refusing ask is `Budget(Pairs)` at depth 35. 65,458 of its 65,498
    splits are departure splits with both faces at that `Local` exit
    (`unpresented:plane:Local` at the `[e1, e2]` arm). Every cut halves
    along the strip's length; the strip's cell ends at 1.2e-3 by its whole
    width.
  - The test's other two refusing asks (`7v7`/`12v1` and `2v1`/`5v1`,
    both `Budget(Pairs)`) spend 64,189 and 64,209 splits at the same exit
    on both faces.
- `sweep` `review_fillet_h6_r1_probes::worst_admitted_obliquity_on_a_tight_rim_is_the_faces_corner`:
  `Budget(Pairs)`, plane `1v1` against plane `3v1` at 90°. Run 48540071534
  traced it in the lite trace, and run 48535357489 traced every pair. The
  refused pair's cells are `9.8e-4` by `1.0e-8`: the strip is 1e-8 wide.
  Both faces are at the same `Local` exit, which the test's whole trace
  reaches 390,488 times.

## Assigned by family (not run here; `#[ignore]`d print rows)

- `sweep` `fillet_h6_cap_rim::print_the_arm_at_a_small_k` (Pairs Plane/Plane)
- `sweep` `review_blend_k_rk_probes::print_rk_probe` (Pairs Plane/Plane)

## What a fix needs

The closed row's sketch: a planar presentation of the strip, the cell
clipped to the face between two line edges across it from each other.
Rebuild it with these bodies as its pins, and retire
`a_strip_middle_is_not_read`.
