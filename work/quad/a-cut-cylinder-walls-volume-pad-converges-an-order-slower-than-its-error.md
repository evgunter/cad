---
id: a-cut-cylinder-walls-volume-pad-converges-an-order-slower-than-its-error
kind: issue
title: A cut cylinder wall's volume pad converges an order slower than its error: 200 to 1000 times the true miss on the grazing split's halves
status: open
opened: 2026-12-15
priority: P3
cost: M
---

refs: [two-volume-pads-pass-their-ceilings-at-the-default-eps]


## Measured

`sweep`'s `a_vertex_on_a_grazing_plane` poses the unit cylinder
(`0 ≤ z ≤ 1`, turned φ 0.9) and splits it by the plane through a seam
vertex at dihedral ψ. The cut wall's halves are integrated by quadrature.
Each half was read at resolutions from `1024·ε` down to `ε`, at the
default ε on origin/main `78dbf2472c`, and its volume was held against
the closed form. With `t = tan ψ` and `θ₀ = acos(1 − t)`, the side cut
off is `(θ₀ − sin θ₀ cos θ₀) − (θ₀ − sin θ₀ cos θ₀ − ⅔ sin³θ₀)/t`.

| ψ | half | rung | miss | pad |
|---|---|---|---|---|
| 30° | above | `1024·ε` | +3.6e-9 | 1.06e-6 |
| 30° | above | `256·ε` | +2.2e-10 | 1.33e-7 |
| 30° | above | `64·ε` | +1.4e-11 | 1.66e-8 |
| 30° | above | `4·ε` | +8.5e-13 | 2.07e-9 |
| 30° | above | `ε` | +5.4e-14 | 2.59e-10 |
| 3° | below | `1024·ε` | -1.5e-9 | 3.26e-7 |
| 3° | below | `4·ε` | -5.7e-12 | 5.08e-9 |

Each refinement step divides the pad by 8 and the miss by 16. So the
pad's remainder bound is one order lower than the rule's real
convergence, and the gap between them grows as the walk refines: from
about 300 times at `1024·ε` to about 5000 times at `ε`. Every pad is
honest.

The blade walls in `cert5_offgrid_knot_rational` do not show it: their
miss stays about 4.4% of the pad at every rung, and both fall 4 times
per step.

## Why it matters

The walk buys width, not accuracy, so a question that has to resolve a
pad pays for an order the rule already has. At `ε` the split's lower half
needs a pad of 5.1e-9 for a true error of 5.7e-12.

## Owed

Find which lane measures the cut wall: the cylinder piece merged across
the seam, whose loops include the tilted section. Then find which
remainder term is an order loose. One candidate is a midpoint-rule
bound that does not use the symmetric cancellation the rule enjoys. If
the term can be tightened soundly, tighten it. If it cannot, say why
here. Not identified in this row.
