---
id: no-first-order-separator-parts-a-tangent-seam-ruling-at-any-depth
kind: issue
title: A tangent (Seam) ruling's heading-bisector plane leans off the common tangent plane in proportion to the cell, so no first-order separator signs the cylinder at any depth
status: open
opened: 2026-12-07
priority: P0
cost: M
refs: [a-cell-beside-a-reflex-chart-corner-on-its-unshared-clip-names-no-zero, the-departure-arm-refuses-valid-bodies-at-the-merged-gate]
---

## Finding

Traced by EMBEDCHART's lane `embedchart/reflex-unshared-clip`
(2026-12-06), on `origin/embedchart/reflex-unshared-clip-measure`
(`embedgate/gate-measure` with main `e5cb19f38b` merged, `TMP_TRACE`,
`TMP_DEPTH` overriding the gate's depth floor), dev profile at
opt-level 1, f64. Ground: `planes_through`, `graph_of` and `sign_on` in
`crates/topo/src/injective.rs`, the departure's reading across a `Seam`.

**Witnesses** (gate-only `editor-core::all` tests, the shared ruling
classed `Seam` by tier 3, the faces tangent along it):

- `intent_s6_d_tangency::a_boss_on_a_revolved_band_is_unproven`: the
  plane `3v3` against the cylinder `5v7` across the ruling `17v1`,
  vertex `9v1`.
- `intent_s6_e_traced_on_a_face::a_hole_parallel_to_the_face_by_value_only_asks_for_the_axis`:
  the cylinder `3v1` against the plane `9v1` across `12v5`, vertex
  `13v1`.

With the cylinder's cell beside its reflex chart corner presented by its
corner point (`Zero::Point`, EMBEDCHART's PR for
`a-cell-beside-a-reflex-chart-corner-on-its-unshared-clip-names-no-zero`;
on the first witness only with the corner line an ulp inside the cell
granted, which that row leaves unread), every separator offered reads
the plane's piece signed and the cylinder `None`: the plane through the
ruling `At(Positive, 1.8e-4)` / `None`, the graph `None` / `None`.

**Why, at any depth.** The plane through the ruling leans off the
common tangent plane by about an eighth of the cylinder's cell in `u`:

| witness | cylinder cell `Δu` | plane normal's lean |
|---|---:|---:|
| first, depth 40 | `2.0e-3` | `2.56e-4` |
| first, depth 48 | `5.1e-4` | `6.39e-5` |
| second, depth 40 | `1.5e-3` | `1.92e-4` |
| second, depth 48 | `3.8e-4` | `4.79e-5` |

Leaving the ruling into the face by `s` (radians of `u`), the cylinder
reads `ψ ≈ r(−θ·s + s²/2)` against a plane leaning `θ`. `∂ψ/∂u` is
then `r(s − θ)`, of one sign over `[0, Δu]` only where `Δu < θ`. With
`θ ≈ Δu/8` that never holds, so no depth signs the corner, and the
split runs to the floor (`Uncertified { Departure }` at depth 40, and at
48). A plane leaning a fixed angle `θ` across the tangent plane would
sign every cell narrower than `θ`. Whether that, or a second-order read
of the tangent plane itself (`the-second-order-arm-certifies-a-declared-wedge-0-edge`
reads `End` edges only), is the right reading is this row's question.

**Reach** (rebuilt from `editor-core::all` and `topo::all` only; lane
C's census lists were not committed): 19 of the 22 tests in the three
buckets Cylinder/Plane, Plane/Cylinder and Cylinder/Cylinder still
refuse `Uncertified Departure at edge` once the corner point is named,
10 Cylinder/Plane and 9 Plane/Cylinder:
`measure/reflex-unshared-clip/buckets.tsv` on
`origin/embedchart/reflex-unshared-clip-measure`.

