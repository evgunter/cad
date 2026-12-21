---
id: a-collapsed-side-whose-rulings-part-at-second-order-has-no-certificate
kind: issue
title: A spline wall whose rulings leave its collapsed side in one direction has no certificate at the gate, where main builds it (the pinned joint at v-degree 1)
status: open
opened: 2026-12-21
priority: P1
refs: [a-pinned-sub-arc-joint-loft-is-refused-at-rest-on-the-gate, a-joint-pinned-in-one-slab-only-runs-past-seventeen-minutes-on-the-gate-after-mains-merge, a-first-order-zero-off-a-cells-middle-at-a-collapsed-side-ends-at-the-budget, 9654]
cost: M
---


**It blocks EMBEDGATE's landing on main.** Main builds this pin; the gate refuses it. That is a build → refused against main, so it waits on this row.

## Finding

`sweep::all pinned_corners_at_the_loft_door::a_joint_pinned_in_one_slab_only_refuses_at_degree_two_and_builds_at_one`
(`crates/sweep/tests/pinned_corners_at_the_loft_door.rs:188`) lofts a half disc at v-degree 1 (`:218`). On main (`d9a79b806e`) the loft builds in 0.24 s (dev, alone). Main asks no at-rest question in a loft's finish: `clearance::asked_at_stall` is the gate's alone. On the gate, the loft's finish asks that question, and the self-pair of the first slab's quarter wall `4v1` at its collapsed side `u = 1` (the semicircle's apex joint, pinned in that slab) cannot be certified at any depth.

**The wall.** Section 1 is section 0 turned about the line through the apex `(0, 1)` along `x`. The arc's tangent at the apex is along `x`, and the turn leaves it fixed. So the slab's ruled wall `S(u, v) = (1 − v)·A₀(u) + v·A₁(u)` has, at the side `u = 1`:
- `S_u = A₀′(1) = A₁′(1)`, one direction for every `v` (|S_u| ≈ 1.414 wherever sampled, never zero, so this is not `a-first-order-zero-off-a-cells-middle-at-a-collapsed-side-ends-at-the-budget`);
- `S_uv = A₁′(1) − A₀′(1) = 0`.

The rulings all leave the apex in one direction and part at second order: `S_v = A₁(u) − A₀(u)` vanishes as `t²` at the side, not `t`.

**Why the blow-up cannot certify it.** Both of PR 9654's certificates at a collapsed side (`crates/topo/src/injective.rs`) read the side to first order, `S_r = t·D_r`:
- `parted_at_collapse` needs the two cells' `D = S_t` on the two strict sides of one plane through the side's point. Here every `D` is one heading.
- `monotone_blown` needs `turn = det(P S_t, P S_tr)` one sign. Here `S_tr` holds zero at the side.

Before PR 9654 the pair refused `CollapsedChart` in 0.6 s. After it, the walk split the pair to depth 16 and refused at the work bound, 2^26 decisions, after 630 s (dev): `a-joint-pinned-in-one-slab-only-runs-past-seventeen-minutes-on-the-gate-after-mains-merge`. Since `embedgate/area-floor-bound`, two readings (`one_heading_at_collapse`, `unturned_at_collapse`) refuse it typed in 0.4 s, `RulingsWithinBand`. They decide, within the band, that the rulings part by less than ε across the face's run from the vertex: a linearisation that only refuses. The pin stays red, asserting the build main makes.

**A second pin of the same shape.** `pinned_corners_at_the_loft_door::a_full_turns_pinned_vertex_builds` (`:89`) lofts a circle turned about the tangent at its vertex. The quarter walls beside the pinned vertex leave it in one heading, for the same reason. On the gate it was already red before `embedgate/area-floor-bound`, refusing `Uncertified { a: 1v1, b: 2v1, arm: Departure }` at the shared vertex (1.0 s, dev). With the readings its first finding is the self pair's, `RulingsWithinBand { face: 3v1 }`. Both are refusals, so this is no build → refused within the gate. The second-order reading clears only the self pair. The two-face Departure may still stand behind it, so whether this pin then builds is not known.

**A third.** `pinned_corners_build::a_pinned_sub_arc_joint_builds_as_a_pinned_corner` (the half disc) was red on the gate refusing at the Departure arm. With the readings, its first finding is the self pair's, `RulingsWithinBand`. As for the full turn, the second-order reading clears only the self pair, and the Departure on its two-face pair may still stand. That Departure is `a-pinned-sub-arc-joint-loft-is-refused-at-rest-on-the-gate`'s finding on the merge of main.

## Next

Spec a second-order blow-up at a collapsed side. Where `S_tr` holds zero along the side's reach in a cell, read `S_r = t²·F` and certify on `F`: the plane parting reads `F`'s headings, and the monotone reading reads the determinant of `S_t` against `F_r`. Then the pinned joint's pin builds as on main (its only finding is the self pair's), and `one_heading_at_collapse` and `unturned_at_collapse` refuse only where the second order does not part either. The full turn and the sub-arc joint may then refuse at their two-face pairs' Departure, which this row does not cover.
