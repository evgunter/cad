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

## Sites 8–10

- **Site 8 is closed and kept.** The `det3` gate in `krawczyk_with`
  (`crates/geom-brep/src/curve_face/spline_face.rs:528`) is the
  contract's own spelling ("its Jacobian enclosure definitely
  invertible", `crates/geom-brep/README.md:1397`), and the module docs
  say the inclusion implies it (`spline_face.rs:17-19`).
  - Measured over all 426 `curve_face` rows, the slow set included, at
    the default ε: the gate declined no box whose Krawczyk image lay
    strictly inside it.
  - So the gate costs no verdict and no cell, and removing it would
    move no row.
- **Site 9 is closed.** The stronger reading the audit named,
  `Surface::cover_over`, does not exist; the only `cover_over` is the
  conic curve's (`crates/geom/src/curves/conic.rs:673`, `:915`).
  - Building a surface cover is new enclosure code, not a meet with
    one the tree holds.
  - It is filed as
    `sectarms/an-analytic-surfaces-rect-enclosure-reads-cos-and-sin-as-two-enclosures`.
  - `injective`'s quadrant-cell reads go with it, where they read
    `Surface::rect_enclosure`.
- **Site 10 is fixed for `Path::at`.** A conic's point over a window is
  met, per axis, with the range of its cover over that window
  (`Cover::range_along`).
  - A unit circle tilted to `(1, 1, 1)` reads 8.6× its true range along
    x over `[0.2, 0.9]` on main, and within 1.05× met with the cover.
  - The row is `a_tilted_arcs_path_over_a_window_reads_about_its_range`.
- **Site 10's `Path::tangent` is closed.** There is no cover of a
  conic's derivative to meet it with, and `cover_over` covers points.

## Sites 2 and 4: measured, not taken

Both were built: site 2 as `φ` over a window met with the mean-value form about its middle, and site 4 as `plane_partial` met with its ratio-by-ratio projection. They were built on PR 9281's met box, with the mean-value form read only where the first-order and met boxes did not decide. They were measured against the rows of the items site 2 was meant to bind, and not taken: **cost 2–4×, no verdict moved.**

- `a-spline-node-the-reading-cannot-account-for-reads-as-a-tangency`: its row `node_rows::a_node_the_reading_cannot_account_for_reads_as_a_tangency` still refuses as before (67 s on 9281's branch, 71 s with sites 2+4).
- `the-spline-sweeps-cell-budget-is-per-piece` and `the-sweep-visits-every-cell-of-a-nearly-osculating-nodes-disc` are the regularity sweep's. It reads `φ` per cell on the wall's box directly (`spline_implicit/sweep.rs`), not through `ChartPhi::over`, so sites 2 and 4 do not reach them. The sweep's own slope and Hessian are out of this unit.
- Cost, debug, one row per process, PR 9281's branch against sites 2+4 on it:

  | row | 9281 | +2+4 |
  |---|---|---|
  | `node_rows::a_node_lists_its_lines_side_and_four_arcs` | 15 s | 56 s |
  | `node_rows::a_loop_through_a_node_names_both_its_ends` | 99 s | 298 s |
  | the six `carry_rows` | 225 s | 521 s |

- The two sites compound, measured on the four-arcs row with each switched off in one binary:

  | variant | time |
  |---|---|
  | both | 63.6 s |
  | without site 4 | 33.5 s |
  | without site 2 | 26.2 s |
  | neither | 24.0 s |

  The mean-value form reads two partials per cell the boxes leave undecided, and site 4 makes each partial dearer.
- Those undecided cells straddle the section, where the mean-value form cannot decide either, so reading it lazily does not recover the cost.
- What would make them worth taking is a reader whose verdict the order-0 reading costs. The mean-value form would then be confined to that reader, or to cells beside a critical point of `φ`.
