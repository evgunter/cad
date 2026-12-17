---
id: the-bar-mirrored-on-the-donuts-meridian-plane-refuses-its-departure-at-every-eps
kind: issue
title: The bar on the donut's meridian plane, mirrored, refuses its departure across the shared meridian at Interval at every ε once plane × torus is on the section value
status: open
opened: 2026-12-17
priority: P2
cost: M
refs: [the-torus-carriers-value-on-a-planes-shared-curve-is-enclosed-past-the-band-at-1e-12, the-plane-torus-conic-pairs-on-the-section-value]
---



Found by the U2 lane (`sectcone/plane-torus-on-the-value`, PR 9507).
That lane builds the closed plane × torus poses on the section value
and seats their germs on the carried lane by foot parameter.

**The row.** `sweep::all a_reflex_corner_on_a_cells_side::the_bar_on_the_meridian_plane_at_interval`.
The ring torus `(2, ½)` about `y` and the bar `[−3, 3] × [0.2, 1.2] × [0, 3]`,
built at `Interval`. Two ops refuse when mirrored across the generic
plane:

- `T ∪ P` refuses as `Uncertified { a: 4v1 (torus), b: 10v1 (plane z = 0), shared: Edge(17v1), arm: Departure }`;
- `T − P` refuses the same way, on `4v1` against `6v5`.

Both refuse at the default ε and at 1e-6. Every other op and pose is
embedded. At 1e-12 the same two were already pinned
(`the-torus-carriers-value-on-a-planes-shared-curve-is-enclosed-past-the-band-at-1e-12`).
At base `7a535d6ba` they are embedded at the default ε and at 1e-6.

**What differs.** The results were dumped at `Interval`, `T ∪ P`, as
built and mirrored, at the default ε. The helper branches were
`sectcone/plane-torus-on-the-value-diag` and `-diag-base` (runs
50005660173 and 50005663439). The two bodies have the same faces,
edges and curve kinds, and the same vertex points. Only four curves
differ: the two meridian arcs on `z = 0` and the two concentric arcs
on `y = 0.2`. On each, the selector's witness point moves by
ulp-level amounts, and the circle's enclosure is tighter on the head.
For the mirrored meridian `27v5`, the edge `17v1`'s curve:

| | base | head |
|---|---|---|
| `param_start` | `[−9.8e-15, 7.5e-15]` | `[−5.3e-15, 2.7e-15]` |
| `param_end` width | `5.6e-14` | `1.6e-14` |
| `max_residual` | `2.7e-14` | `1.06e-14` |

So the body is the same body, enclosed tighter, and the embedding
door no longer certifies the departure across the meridian.

**Untraced:** which cell refuses, and why a tighter curve loses the
departure at a band of `1e-9`. The 1e-12 trace (the torus carrier's
`ψ` on the curve, `±6.2e-12`) cannot reach the default band.

**Held:** the row pins the mirrored `T ∪ P` and `T − P` refusing on a
plane and a torus at every ε (`mirrored_pose`), not only at 1e-12.

**The question for EMBED** is whether the refusal is a cell placed at
the reflex corner by the curve's enclosure, as at 1e-12, or a reading
that a tighter curve should not lose.
