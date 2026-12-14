---
id: enclosures-read-a-weaker-bound-where-a-stronger-one-exists
kind: issue
title: Ten enclosure sites read a first-order or order-0 bound where the tree already has a tighter one (rect_box without the net hull, φ at order 0, world-axis 4-D exclusion, …)
status: dispatched
opened: 2026-12-14
branch: sectarms/enclosure-rect-box
pr: 9281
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
   - Measured on a dome at h = 1/256: 512× the true range at the apex and 3.6× at a generic point. The restricted net reads 2× and 1.00×. PR 9281's scratch measurement on that dome read the apex at 1024×. Neither first-order ratio is pinned: the row `the_point_box_beside_a_domes_apex_is_its_ranges_width` pins the met box (at most 4× at the apex and 1.5× at a generic point).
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
6. **The torus and cone ℝ³ `graph_margin`** (`enclose.rs:759`) read the gradient as an order-0 box. `secttorus/the-torus-doors-tube-straddles-transverse-poses-at-a-coarse-band` names this enclosure.
7. **The cylinder arm of `implicit_enclosure`** (`enclose.rs:359`) has no mean-value meet, unlike the torus and cone arms. Measured: 2.0× against 1.002×. One open item says this is already met, which is wrong for the cylinder arm.
8. **The curve × spline-face Krawczyk** (`spline_face.rs:510`) adds a raw `det3` gate. The proof already gives invertibility (`krawczyk.rs:7-10`), so the gate can only decline boxes the operator would decide. No row found.
9. **The analytic arm of `Surface::rect_enclosure`** (`surfaces.rs:1181`) reads `cos u` and `sin u` independently, though `Surface::cover_over` exists. Clearance, `cell_region` and `injective` read it.
10. **Low priority:** conic `Path::at`/`tangent` and `injective`'s quadrant-cell reads.

Line numbers are as of `b173f9a63a`.

**Not in this unit.** The sweep's own slope and Hessian (PR 9242's parts 1 and 2) are built under `the-sweep-visits-every-cell-of-a-nearly-osculating-nodes-disc`. Second-derivative nets exist (`geom_core::spline::cell_second_quotients`, `patch_bound::PatchCell::{s_uu,s_uv,s_vv}`), but before PR 9242 only `mesh::nurbs_cert`, `offset_meters` and `dihedral` read them.

## Done when

- Sites 1–7 read the stronger enclosure, met with today's where both are sound, each through one shared reading rather than a copy per site.
- Each site is measured against the rows of the items it binds, and the PR body says which items move.
- Sites 8–10 are each fixed or closed with a reason.
- The items above are updated to match.
