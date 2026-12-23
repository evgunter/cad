---
id: the-graphs-side-readings-across-a-runs-junction-read-psi-continuous
kind: issue
title: The graph separator's side and curve readings under a run read ψ as continuous across the junction, where γ steps from one edge's graph to the next's
status: open
opened: 2026-12-16
priority: P2
cost: M
---


## Finding

Split off `the-graph-separators-corner-value-on-a-run-is-not-shown-across-the-junction` (closed by `embedchart/run-junction`), whose last paragraph left it unasked.

- **Where.** `sign_on`'s `Zero::Curve` and `Zero::Side` arms under `Psi::Graph` with a run (`crates/topo/src/injective.rs`, `sign_on`, the `(Some(on), Psi::Graph { .. })` arm and `departs`), which read `ψ∘Φ` zero along the side or curve by membership (`Along::under_graph`) and its sign inside from the rate across it (`Psi::rate`, `rate_on`), with `γ′` in `slope`.
- **Why it is not shown.** Under a run, `γ` is the edge's graph up to some `s*` and the next edge's past it, `s*` between the two carriers' points at the vertex (`Junction`'s docs, `Psi::corner_value`'s). The two carriers meet the vertex only within their end tolerances, so `γ` may step at `s*` by up to about `|∇ψ|·(tol_e + tol_o)`. `Psi::Graph`'s gradient `m − γ′·t` holds wherever `γ` is differentiable, which is not at `s*`. A face's rectangle whose image straddles `s = s*` is read as if `ψ∘Φ` were continuous across it: zero along the side, and of the rate's sign inside. Whether a path from the zero side into the rectangle can cross the step, and what that costs, is not argued. `t` is chosen square to both faces' leaving directions at a run (`square_to_both`), which keeps such paths near one `s`, but that choice is a heuristic and certifies nothing.
- **The step's size, as measured.** On the straight-angle fixture (`a_runs_junction_is_read_off_the_two_carriers_points_at_the_vertex`), the disc is presented at the vertex only where the circle's and the ellipse's points there lie within about ε of each other across their tangent: split between the two carriers, it presents at `0.9ε` and not at `1.1ε`, either way (the row pins both; review B of PR 9472 put the boundary between `0.9ε` and `1.0ε`). Whether every presentation of a run bounds it so, or only this fixture's, is not shown.
- **Reach.** The census door over the topo lib reaches the graph's run at a listed vertex only in unit rows (the closing PR's measurement). The side and curve arms under a run graph were not counted.

## What would fix it

Show that every rectangle the run's side or curve arm reads stays on one side of `s*`, or bound the step against the band, as `Psi::corner_value` holds it for a corner by reading both graphs.
