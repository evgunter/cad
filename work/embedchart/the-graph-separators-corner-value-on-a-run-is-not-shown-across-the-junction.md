---
id: the-graph-separators-corner-value-on-a-run-is-not-shown-across-the-junction
kind: issue
title: The graph separator's corner value on a run is not shown across the junction, where the two edges' carriers meet only within their end tolerances
status: closed
closed: 2026-12-16
pr: 9472
branch: embedchart/run-junction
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


## Closed (2026-12-16, lane `embedchart/run-junction`)

Fixed by **two roots**. `Psi::Graph` carries the run's `Junction`: the edge's carrier at the run's vertex parameter held to the piece (`from`), the next edge's carrier at its own end parameter at that vertex held to the parameters the running face reaches (`onto`, `graph_run`), and the sign `s` advances by onto the run. `Psi::corner_value` reads a corner off `root` where its `s` is decided on the edge's side of both roots, off `onto` where it is decided on the run's side of both, and by the hull of the two otherwise. The sides are decided by sign at `SELF_INTERSECTION_GRAPH`, and a value that does not certify reads the hull.

**What `γ` is between the two roots.** It is the edge's graph up to some `s*` and the next edge's past it, with `s*` anywhere between `s(from)` and `s(onto)`. Over a gap, each graph is extended toward `s*` with slopes in `slope`. Over an overlap, each is its own graph up to `s*`. On its side of `s*` each reading is the mean value theorem through its own root, so for every point of the corner one of the two holds `ψ`, wherever `s*` lies. The hull holds `ψ` across the step, and decides zero only where both readings are within ε.

**Why not refuse.** Measured on `embedchart/run-junction-measure` (census door `TMP_GATE` from `8645ba3231`, `TMP_RJ` switches, `TMPRJ` stamp; dev profile, opt-level 1):

- The topo lib door (1554 asks, all but the notch slow rows and, for `conceded` and `refuse`, the two `tongue_rows` slow rows, which ran past 30 min under the door at opt-level 1 and were stopped in the first run too) is identical ask by ask under the two-roots reading, main's reading (`conceded`) and the refusal (`refuse`): 1530 E / 0 R / 24 Crosses each.
- The junction reading is reached only in unit rows: the straight-angle row and the two new rows.
- The sweep conic witnesses (PR 9466's 59 tests, the two slow notch and spiric rows left out) read 3949 asks, 3777 E / 38 R / 134 Crosses, under the two-roots reading, as PR 9466 read them. The fat bar holds at 253 / 12, and the junction reading is never reached. `conceded` and `refuse` were not run over the sweep: each changes only what that unreached call returns, so neither can move a sweep verdict.
- Refusing costs the straight-angle row's certificate (`the quadrant off the disc`): a corner at `V` on a smooth run straddles `s(V)` by rounding. That is a certificate we want.
- The refusal as stated is also unsound where the two graphs overlap. With the next edge's root behind the edge's, a corner decided on the edge's side of its own root may still lie past `s*`. The new unit row's overlap leg is signed under `refuse`, and is a false certificate.

**The step's reach.** On the straight-angle fixture, the disc is presented at the vertex only where the two carriers' points there lie within about ε of each other across their tangent. Split between the two, it presents at `0.9ε` and not at `1.1ε`, in either direction. So the presentation-level row (`a_runs_junction_is_read_off_the_two_carriers_points_at_the_vertex`) pins the junction's roots and direction, and that no certificate is lost. The red-under-main witness is at the separator: `across_a_runs_junction_a_corner_is_read_off_the_graph_on_its_side` (the next graph `2ε` and 1 µm off).

The rate and membership readings across the step are filed P2: `the-graphs-side-readings-across-a-runs-junction-read-psi-continuous`.
