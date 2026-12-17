---
id: the-graph-separators-corner-value-on-a-run-is-not-shown-across-the-junction
kind: issue
title: The graph separator's corner value on a run is not shown across the junction, where the two edges' carriers meet only within their end tolerances
status: open
opened: 2026-12-16
priority: P1
cost: M
---


## Finding

Found by review A of PR 9466 (MINOR).

- **Where.** `Psi::corner_value`'s graph arm (`crates/topo/src/injective.rs:17685`) reads `ψ` at a corner off the graph's root as `m·w − (t·w)·slope`. That is the mean value theorem, which needs `γ` to be continuous between `s(root)` and `s(corner)`. At a vertex the pair shares alone, the root is the shared edge `e`'s carrier at V's end parameter (`graph_pieces`, `injective.rs:21634`, the root at `injective.rs:21737`).
- **Why it is not shown on a run.** Where one face's curved side runs on along its next edge `o` (`graph_run`, `injective.rs:21870`, the run end read at `injective.rs:21695`), `piece` stops at V's parameter. Past it, `γ` is `o`'s graph, not `e`'s carrier continued. `e`'s carrier at `t_V` and `o`'s carrier at its own end both pass V only within their certified end tolerances. So the two graphs need not meet. Their points there differ by some `Δ` with `|Δ| ≤ tol_e + tol_o`, and `ψ` may step at `s(V)` by `(m − γ′(ξ)·t)·Δ`. That is at most `sup |∇ψ|·(tol_e + tol_o)`, and after the division by `|∇ψ|` it is a distance slack of about `(|∇ψ|_hi / |∇ψ|_lo)·(tol_e + tol_o)`. A corner whose `s` lies past `s(V)`, on the run's side, is then held by the reading only to within that step. The doc says so (`corner_value`, "Where the graph runs on along a next edge").
- **Not worse than main.** Main read that corner zero by membership, which concedes the same step and also the corner's own offset. The value reading is stricter wherever the corner lies on `e`'s side.
- **Reach.** The census door over the topo lib and 61 sweep conic witnesses (PR 9466) reaches the graph's corner arm at a listed vertex only in unit rows. One of them is on a run: `a_straight_angle_of_two_conics_at_a_vertex_alone_parts_a_corner_off_it`, whose corner reads `|ψ| ≤ 3.2e-16`. No body is witnessed.

## What would fix it

Each of these is sound. Choose by what it costs.

- **Two roots.** Read the corner off `e`'s root and also off `o`'s carrier at its end parameter at V, and hull the two readings. Each holds on its own side of the junction. Then name what `γ` is between `s_e(V)` and `s_o(V)`, where the two graphs overlap or leave a gap, and show that the hull holds there too. That needs `RunEnd` to carry `o`'s end point into `Psi::Graph` (or into the `On` the arm reads).
- **Refuse the run side.** Answer no zero where `on.run` ends at the listed vertex and `t·w` is not decided on `e`'s side. A corner at V straddles `s(V)` within rounding, so this would probably cost the straight-angle row its certificate. Measure that first.

Whether the rate readings across a run (`sign_on`'s curve arm under a run graph) need the same care at the step is a separate question. It is not asked here.

