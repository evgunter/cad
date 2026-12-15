---
id: enclosures-read-a-weaker-bound-where-a-stronger-one-exists
kind: issue
title: Ten enclosure sites read a first-order or order-0 bound where the tree already has a tighter one (rect_box without the net hull, φ at order 0, world-axis 4-D exclusion, …)
status: open
opened: 2026-12-14
priority: P2
cost: H
---


## Found (read-only audit at `b173f9a63a`, 2026-12-14)

Filed from the audit Ev asked for on PR 9242 ("are there any analogous
situations that should do the same thing?"); Ev approved this unit
there (2026-12-14): "yes, sounds good! hopefully this will also let us
reduce code duplication". The audit read most of `ssi`,
`spline_implicit`, `curve_face/spline_face`, `krawczyk`, the enclosure
code in `geom` / `geom-core` and a few `topo` readers; it did not read
`props/quad`, `pcurve_cache`, `mesh` or most of `topo`.

Each site below reads a weaker enclosure, and the tree already holds a
stronger, equally sound one. Ranked:

1. **`NurbsBoxes::rect_box`** (`crates/geom-brep/src/ssi/enclose.rs:1680`).
   - The first-order box is read from the whole span cell's derivative and never met with the window's own net hull (`rect_enclosure`).
   - Measured on a dome at h = 1/256: 512× the true range at the apex and 3.6× at a generic point. The restricted net reads 2× and 1.00×.
   - Read through it: chart-lane exclusion, `Reader::clears`, `PairBoxes::residual`, `Pair::gap` and `one_arc`.
   - `ssiedge/the-chart-sweeps-first-order-box-reads-its-derivative-off-the-whole-span-cell` covers the derivative, not the missing hull meet.
2. **φ composed at order 0 over an interior cell** (`implicit_chart.rs:141`, `cells.rs:192`, `ChartPhi::over`).
   - The chart's mean-value form exists but is used only along edges. `PatchComposite::cell_bound` exists too.
   - Measured on an oblique pose: 1800× at the apex, against 4× for the mean-value form.
   - Three open items record it binding (budget spent beside a node or near a touch).
3. **`sweep_pair`, the NURBS × NURBS 4-D exclusion** (`exhaust.rs:1416`).
   - It reads world-axis boxes. `four::mean_value_excludes` exists, but only the face walk calls it.
   - It binds in `ssiedge/the-nurbs-pair-all-exhausts-its-cell-budget-on-a-small-loop` (out of cells after 33 s).
4. **`boundary::plane_partial`** (`boundary.rs:281`) reads `n·S_d` per coordinate, though `transverse_readings` in the same module already projects first. It feeds `ChartPhi::partial`.
5. **`four::graph_margin`** (`four.rs:823`) reads cofactors over an order-0 Jacobian. It is the two-chart twin of `chart_transverse_margin`.
6. **The torus and cone ℝ³ `graph_margin`** (`enclose.rs:759`) read the gradient as an order-0 box. `secttorus/the-torus-doors-tube-straddles-transverse-poses-at-a-coarse-band` names this enclosure. Measured, not taken ("Sites 6 and 7"): the tree holds no stronger reading of most of it.
7. **The cylinder arm of `implicit_enclosure`** (`enclose.rs:359`) has no mean-value meet, unlike the torus and cone arms. Measured: 2.0× against 1.002×. One open item says this is already met, which is wrong for the cylinder arm.
8. **The curve × spline-face Krawczyk** (`spline_face.rs:510`) adds a raw `det3` gate. The proof already gives invertibility (`krawczyk.rs:7-10`), so the gate can only decline boxes the operator would decide. No row found.
9. **The analytic arm of `Surface::rect_enclosure`** (`surfaces.rs:1181`) reads `cos u` and `sin u` independently, though `Surface::cover_over` exists. Clearance, `cell_region` and `injective` read it.
10. **Low priority:** conic `Path::at`/`tangent` and `injective`'s quadrant-cell reads.

Line numbers are as of `b173f9a63a`.

**Not in this unit.** The sweep's own slope and Hessian (PR 9242's parts 1 and 2) are built under `the-sweep-visits-every-cell-of-a-nearly-osculating-nodes-disc`. Second-derivative nets exist (`geom_core::spline::cell_second_quotients`, `patch_bound::PatchCell::{s_uu,s_uv,s_vv}`), but before PR 9242 only `mesh::nurbs_cert`, `offset_meters` and `dihedral` read them.

## Sites 6 and 7

- **Site 7 is fixed.** The cylinder arm of `implicit_enclosure` meets
  its direct form with the mean-value form about the box's centre, as
  the torus and cone arms do (`ssi/enclose.rs`, `Radial`). A refused
  side of the meet leaves the other.
  - A cylinder tilted to `(1, 2, 3)`, over a box of half-width 1e-2:
    1.66× its sampled range on main, within 1.1× met.
  - The row is `a_tilted_cylinders_form_over_a_box_is_about_its_range`.
  - The only open item naming the implicit enclosure's mean-value form,
    `secttorus/tilted-plane-torus-rung-three-arm-is-unretired`, says it
    of the torus arm, which is right; no item needed correcting.
- **Site 6: measured, not taken: no binding row, and most of the slack
  needs new code.** The torus and cone gradient
  boxes (`implicit_gradient_enclosure`, read by `graph_margin`, limb
  3's two-point graph quantity) are first order in the box's width,
  but their slope constant is several times the gradient's own.
  Measured as width per `2h`, the enclosure against the sampled range,
  `h` from 1e-1 to 1e-3 (the ratio is constant in `h` below 1e-2):

  | pose | ∂x | ∂y | ∂z |
  |---|---|---|---|
  | torus `R 1, r 0.3`, outer equator `(1.3, 0, 0)` | 11.8 / 3.10 | 0.78 / 0.77 | 4.9 / 3.33 |
  | the same torus, `(0.7, 0.7, 0.3)` | 11.4 / 3.34 | 11.4 / 3.34 | 6.6 / 3.05 |
  | the same torus, inner `(0, −0.7, 0)` | 1.44 / 1.44 | 10.5 / 2.91 | 6.2 / 3.34 |
  | cone `α 0.5`, on `x` at `z 1` | 3.2 / 0.001 | 1.61 / 1.61 | 3.2 / 0 |
  | the same cone, oblique at `z 1` | 2.96 / 1.80 | 3.41 / 1.35 | 3.2 / 0 |
  | the same cone, on `x` at `z 0.3` | 10.8 / 0.008 | 5.39 / 5.39 | 10.8 / 0 |

  - The cone's `∂z` is constant on the surface's level sets and its
    `∂x` flat along `x`, yet each reads about `3/z` per unit width.
  - The cone's `∂z` slack is not for want of a Hessian. It is
    `axial_split`'s `w = q − â(q·â)`, two terms sharing `q`, the defect
    site 7 fixes for `|w|²`, one level down. Forming `(I − ââᵀ)` first
    reads it at 0 against 3.2 (PR 9325's review). That is filed as
    `sectarms/the-axial-forms-subtract-two-terms-sharing-q-componentwise`,
    with the cylinder's gradient, which has the same defect.
  - The rest, the cone's `∂x` and the torus's columns, has no tighter
    reading in the tree to meet with: neither form has a Hessian
    enclosure (the sphere and cylinder read `J·q` off a constant
    `Hessian`), and the mean-value form of the gradient needs exactly
    that.
  - No open item's row binds on it today. The item that named it,
    `secttorus/the-torus-doors-tube-straddles-transverse-poses-at-a-coarse-band`,
    is answered by limb 3's halving (PR 7776) and sits in review.

## Done when

- Sites 1–7 read the stronger enclosure, met with today's where both are sound, each through one shared reading rather than a copy per site; a site where the tree holds no stronger reading, or none binds, is closed with its measurement instead (site 6, "Sites 6 and 7").
- Each site is measured against the rows of the items it binds, and the PR body says which items move.
- Sites 8–10 are each fixed or closed with a reason.
- The items above are updated to match.
