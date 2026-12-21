---
id: the-pinned-joints-two-face-pair-at-its-moving-slab-spends-the-pair-budget
kind: issue
title: The pinned joint at v-degree 1, its self pairs certified at order two, spends the pair budget on a two-face pair beside the moving slab's collapsed side
status: open
opened: 2026-12-21
priority: P1
refs: [a-collapsed-side-whose-rulings-part-at-second-order-has-no-certificate, a-pinned-sub-arc-joint-loft-is-refused-at-rest-on-the-gate, a-pair-sharing-a-vertex-alone-routed-to-the-certificate-cannot-be-told-a-touch-away-from-it]
---

## Finding

`sweep::all pinned_corners_at_the_loft_door::a_joint_pinned_in_one_slab_only_refuses_at_degree_two_and_builds_at_one` (`crates/sweep/tests/pinned_corners_at_the_loft_door.rs:188`) lofts a half disc at v-degree 1. Its section 1 is section 0 turned about the apex tangent (`:197`). Main builds it, asking no at-rest question.

On `embedgate/second-order-collapse`, a prototype of the order-two monotone reading certifies the self pairs of both collapsed faces at depth 0 to 2: `4v1` (high side `u = 1`) and `5v1` (low side `u = 0`, the moving slab's). The loft then refuses `EmbeddingUncertified { Budget { Pairs { max_cell_pairs: 65536 } }, a: 5v1, b: 8v1 }` after 241 s (dev, alone). That is a two-face pair, which spends the whole cell-pair budget. The measurement is in `a-collapsed-side-whose-rulings-part-at-second-order-has-no-certificate`, "Measured on the pinned joint".

Not read yet: which face `8v1` is, what `5v1` and `8v1` share (by the shape, the pinned vertex, or an edge leaving it), and which arm splits them. It is plausibly the same class as one of two existing rows, neither confirmed:
- the full turn's and the sub-arc joint's two-face `Departure` at a pinned vertex (`a-pinned-sub-arc-joint-loft-is-refused-at-rest-on-the-gate`);
- the pair budget spent beside a vertex two faces share alone (`a-pair-sharing-a-vertex-alone-routed-to-the-certificate-cannot-be-told-a-touch-away-from-it`, whose rows refuse on the same `Pairs` budget).

If it is the second, PR 9721's cap would end it typed sooner, but would not build it.

The pin stays red and in the slow set on this row.

## What would settle it

Read the pair: the faces, what they share, the arm and depth the walk spends the budget at. Then place it on the departure row that owns its shape, or make it this row's. It blocks the pin as `a-collapsed-side-whose-rulings-part-at-second-order-has-no-certificate` does, so the pin builds on the gate only once both are done.
