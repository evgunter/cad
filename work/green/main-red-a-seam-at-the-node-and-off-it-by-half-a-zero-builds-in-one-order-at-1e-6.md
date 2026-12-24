---
id: main-red-a-seam-at-the-node-and-off-it-by-half-a-zero-builds-in-one-order-at-1e-6
kind: issue
title: Main red (ε = 1e-6): bisector_nodes::a_seam_near_a_node_answers_alike_in_either_operand_order, one order builds and the other refuses at θ = π/2, B's seam 0.5 zeros off
status: open
opened: 2026-12-10
priority: P2
cost: M
---



Found by TANG U2f (branch `tang/pinch-u2f-trace`) running the
`bisector_nodes` rows at three ε for its regression check. Measured on
`origin/main` at `c9785445` in a clean worktree, with the same payload
on the branch.

**What.** `sweep bisector_nodes::a_seam_near_a_node_answers_alike_in_either_operand_order`
(`crates/sweep/tests/bisector_nodes.rs`, its `assert_eq!` on whether
both orders build) fails at `CAD_TOLERANCE_EPS=1e-6` only:

> θ = 1.5707963267948966, A off 0 zero, B off 0.5 zero, ∪: one order
> builds and the other refuses: Ok(Body(…)) … left: true, right: false

Default ε and 1e-12 pass. No `work/` row names this test at 1e-6
(grepped `work/` for the test's name; the rows that name it are
`tang/three-crossings-in-band-along-one-seam-refuse-by-sweep-order`
and `embedwalk/the-distance-walk-runs-to-its-floor-beside-a-lens-node`,
neither at this ε and pose).

Likely the class `tang/three-crossings-in-band-along-one-seam-refuse-by-sweep-order`
holds (a seam in band of the node, the sweep's order deciding), at a
pose that ε reaches; not read further here.
