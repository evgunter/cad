---
id: a-fillets-tangent-joint-is-solved-again-over-a-box-after-the-census-found-it
kind: unit
title: A fillet arc's joint with its leg and with its wall's edge is solved again after the span ends found it, and over a box neither re-solving reads (curve_pair_pose_level_arc, curve_pair_pose_basin)
status: closed
opened: 2026-12-23
closed: 2026-12-23
priority: P1
cost: M
branch: boxfinish/an-arc-pairs-level-angle-over-a-box
pr: 9951
refs: [delete-the-box-scalar-sweep-leaf-switch, the-census-reads-within-one-solid-the-number-the-question-reads-beside-a-shared-cell]
---

Corpus `declared_tangency`, the fillet's `Toward` components (`#v6`,
`#v10`) and radius (`#v8`) boxed at 1e-4 of their value: certified in one
leaf on main, undecided with the box-scalar leaf deleted, at `Assemble`.

## Traced (2026-12-23, ε 1e-9)

**The pairs are inside the filleted body**, none is between the two
bodies: its fillet arc on each cap, at the joint with each neighbour.
`topo::census::sweep_curved_edge_edge` asks `curve_pair::meet` of them.
In each, `end_candidates` has found the one meeting, the shared vertex,
before the pose solves for it again in `curve_pair/pose.rs`:

- **the arc against its tangent leg** (`line_conic`, level). The found
  meeting `J` is a double root, and its reflection is `J` a turn on.
  `Slant::read` picks the ends of the arc `|R| ≤ e` by the signs of
  `lo + e` and of `θ − θ_hi`. The true `lo` is 0 and `θ − θ_hi` is exactly
  half a turn, so over the box both picks are hulls of two angles a turn
  apart, and the width folded by `floor` is `[−4π, 6π]` for a true
  `4e-4`. `curve_pair_pose_level_arc` (π less it) reads `±5π`;
- **the arc against the wall's edge standing on the joint** (`line_conic`,
  crossing). The polish's window adds `|q − crossing|`, true 0, `1.8e-3`
  wide at 1e-4; the window's piece order is then undecided
  (`curve_pair_pose_window_piece`), the arc is read as half a turn, and
  the basin fails (`curve_pair_pose_basin`). `#v6` and `#v10` only.

**On main, with no deletion:** a filleted L extruded at `Sym<Interval>`,
taken, then `validate_pseudomanifold` with no records. Findings: radius
± 5e-5 and wider, 8; `dx` ± 1e-5, 8 (the basin alone); `dx` or `dy`
± 1e-4, 16. None at `f64`, at ±ε/16, or at ± 1e-6.

**Whether it should be asked.** No: within one solid the census searches
nothing (DESIGN `[topology.tiers]`, Ev on PR 9621). EMBED's
`the-census-reads-within-one-solid-the-number-the-question-reads-beside-a-shared-cell`
removes the search and waits on `the-at-rest-gate-certifies-embedding`.

**What reads at every joint and width measured:** the residual and its
slope at the found meeting, `R(θ_J)` and `R′(θ_J)`, and the found
meeting's distance from the plane crossing, each a symbolic zero.

## Built (2026-12-23)

`pose.rs` asks first whether the found meeting is all of them (its module
docs, "A found meeting that is all of them"): in the plane, whether its
reflection runs any distance from it (`curve_pair_pose_found_run`);
across, whether the crossing is steep enough for one stretch
(`curve_pair_pose_found_one`). `#v6`, `#v8` and `#v10` certify in one leaf
at 1e-4 on the deletion's tree with the change applied.

Both rest on a list of ends that is whole, every end and ring decided.

The class sweep found one sibling that answers wrongly over a box:
`two-circles-boxed-from-a-tangent-to-a-crossing-read-one-meeting-with-the-ring-undecided`.
Two more refuse:
`a-found-end-is-solved-for-again-across-two-conics-planes-and-in-the-ellipse-subdivision-and-refuses-over-a-box`.
