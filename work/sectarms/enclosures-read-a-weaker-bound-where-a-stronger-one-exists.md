---
id: enclosures-read-a-weaker-bound-where-a-stronger-one-exists
kind: issue
title: Ten enclosure sites read a first-order or order-0 bound where the tree already has a tighter one (rect_box without the net hull, φ at order 0, world-axis 4-D exclusion, …)
status: open
opened: 2026-12-14
priority: P2
cost: M
---


## Found (read-only audit at `b173f9a63a`, 2026-12-14)

Filed from the audit Ev asked for on PR 9242 ("are there any analogous
situations that should do the same thing?"); Ev approved this unit
there (2026-12-14): "yes, sounds good! hopefully this will also let us
reduce code duplication". The audit read most of `ssi`,
`spline_implicit`, `curve_face/spline_face`, `krawczyk`, the enclosure
code in `geom` / `geom-core` and a few `topo` readers; it did not read
`props/quad`, `pcurve_cache`, `mesh` or most of `topo`.

Each site below reads a weaker enclosure where, as the audit read it,
the tree already holds a stronger, equally sound one. The sections after
"Done when" record where measurement found otherwise. Ranked:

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

## Sites 8–10

- **Site 8 is closed and kept.** The `det3` gate in `krawczyk_with`
  (`crates/geom-brep/src/curve_face/spline_face.rs`) is one reading of
  the contract's "its Jacobian enclosure definitely invertible"
  (`crates/geom-brep/README.md:1397`); the module docs say the
  inclusion implies it.
  - Measured over all 426 `curve_face` rows, the slow set included, at
    the default ε, and again by PR 9288's review over the 428 lib rows
    (106 779 boxes passed, 28 439 declined): the gate declined no box
    whose Krawczyk image lay strictly inside it.
  - So it cost no verdict and no cell on those rows. Nothing guards
    that; it is a measurement, recorded here.
- **Site 9: measured, not taken.** Built: an analytic carrier's
  `Surface::rect_enclosure` (`crates/geom/src/surfaces.rs`) met with its
  cover over the rectangle (`Surface::cover_over`,
  `crates/geom/src/cover/readings.rs`), per world axis, through
  `surfaces/nurbs.rs` `meet_vec`. No verdict moved, and one reader's row
  runs 57× slower at 1e-6 and 113× at 1e-12, so it is not taken.
  - The build is commit `eae0f61e3f` in PR 9288's history, with its row
    `an_analytic_rect_enclosure_is_about_its_range`, so it can be re-run.
  - Site 10's second clause, `injective`'s quadrant-cell reads, reads
    through this `rect_enclosure`: it went with site 9, measured in the
    731 rows below and not taken.
  - Width: over 0.05 × 0.05 rectangles of every analytic fixture,
    tilted, up to 11× the sampled range on main (the torus; 4–9× the
    others), within 1.05× met.
  - Cost: one `Cover::patch` (or ruled cover) and six supports per
    `rect_enclosure` call. Over the 731 `topo` clearance, `cell_region`
    and `injective` rows, all pass on both sides with the same verdicts;
    debug, on a shared box:

    | ε | 731 rows | `injective::tied_rows::a_bend_one_band_either_side_of_the_band_is_read_by_its_true_sign` | `injective::presentation_rows::mirrored_and_recharted_wedges_never_certify_a_meeting` |
    |---|---|---|---|
    | 1e-6 | 57 → 70 s | 0.04 → 2.3 s | 2.5 → 5.1 s |
    | 1e-12 | 487 → 472 s | 0.03 → 3.4 s | 2.3 → 6.7 s |

    The 1e-12 total is dominated by one spline-lamina row (404 → 373 s).
    At the default ε the branch read 2.4 s and 4.8 s on the same two
    rows; main's default run could not be built here (its compiler was
    killed for memory).
  - A cover cached once per surface would likely remove the cost; that
    is the route to take if a verdict ever needs the tighter bound.
- **Site 10's `Path::at`/`tangent` is fixed, both halves.** A conic's point and tangent over a
  parameter window are each met, per axis, with that axis's first
  harmonic read over the window whole (`ConicPoly::extent` for the
  point, `ArcWindow::extent` of the height's slope for the tangent),
  the reading `curves::boxes` takes for a conic arc's box.
  - A unit circle tilted to `(1, 1, 1)` reads 8.6× its point's range
    along x over `[0.2, 0.9]` on main and 2.1× its tangent's; within
    1.05× met.
  - The row, `a_tilted_arcs_path_over_a_window_reads_about_its_range`,
    takes a circle, an ellipse held at its centre and one held on its
    arc, near the origin and 1.2 km out, over windows inside a quarter
    turn, past `π` and past `2π`.
  - Cost: over the 426 `curve_face` lib rows, 59 of which walk, the
    cells walked (counted by a probe not committed) are 136 127, 71 558 and 149 853 at the default ε, 1e-6
    and 1e-12 on main and here alike. No row's count moved and no
    verdict moved; the time is within the box's noise.

## Sites 2 and 4: measured, not taken

The mean-value form in `ChartPhi::over` (and site 4, `plane_partial`
met with its ratio-by-ratio projection), as built, measured 2–4× slower
on the node and carry rows, and the one reachable bound row still
refuses: **not taken**.

- The build is on `sectarms/enclosure-mean-value-measured` (at
  `cc7ba27b40`, on an earlier head of PR 9281), so it can be re-run.
  There the mean-value form is read only where the first-order and the
  narrowed boxes do not decide.
- The row measured is
  `node_rows::a_node_the_reading_cannot_account_for_reads_as_a_tangency`
  (`a-spline-node-the-reading-cannot-account-for-reads-as-a-tangency`):
  it still refuses.
- Not measured: `a-curved-whole-reading-spends-its-cell-budget-before-refusing-a-near-touch`,
  whose rows read through `ChartPhi::over` and whose cost is time to
  refusal; PR 9281 answers its in-band poses by escalating.
- Cost, debug, one row per process, on a box shared with other builds,
  so wall clock and loaded (the same row reads 15 s in one table and
  24 s in the other); no cell counts were taken:

  | row | 9281 | +2+4 |
  |---|---|---|
  | `node_rows::a_node_lists_its_lines_side_and_four_arcs` | 15 s | 56 s |
  | `node_rows::a_loop_through_a_node_names_both_its_ends` | 99 s | 298 s |
  | the six `carry_rows` | 225 s | 521 s |

- The two sites compound, on the four-arcs row with each switched off in
  one binary: both 63.6 s, without site 4 33.5 s, without site 2 26.2 s,
  neither 24.0 s. The mean-value form reads two partials per cell the
  boxes leave undecided, and site 4 makes each partial dearer. Those
  cells straddle the section, where the mean-value form cannot decide
  either, so reading it lazily did not recover the cost.

**Site 2's `cells.rs` / `sweep.rs` composition: not built, stays open.**
`pair_section/spline_implicit/cells.rs` (`Reader::image`) and
`spline_implicit/sweep.rs` compose `form.value(form.framed(rect_box))`
directly, the order-0 composition site 2 names; the build above did not
touch them. The regularity sweep's two items
(`the-spline-sweeps-cell-budget-is-per-piece`,
`the-sweep-visits-every-cell-of-a-nearly-osculating-nodes-disc`) read
`φ` there.

## Site 3: measured, not taken

`sweep_pair`'s 4-D exclusion met with `four::mean_value_excludes`, as
built on PR 9281's met box (the build is on
`sectarms/enclosure-site3-measured`, at `a4fb680946`): about 10 % fewer cells, 1.5–2× the time,
no verdict moved. **Not taken.**

- Rows: the 30 NURBS × NURBS pair rows (`ssi::exhaust`, `ssi::pair`,
  `ssi::four`, `nurbs_nurbs_section`), at the default ε, 1e-6 and
  1e-12. All pass on both sides, with the same verdicts.
- Cells examined on the small loops of
  `ssiedge/the-nurbs-pair-all-exhausts-its-cell-budget-on-a-small-loop`,
  `r` from 1e-1 to 1e-3 (every one reads one loop on both sides):

  | ε | PR 9281 | + site 3 |
  |---|---|---|
  | default | 907, 935, 1695, 1507, 1995 | 827, 863, 1473, 1409, 1783 |
  | 1e-6 | 879, 911, 1633, 2215, 1959 | 799, 839, 1411, 1905, 1747 |
  | 1e-12 | 907, 957, 1203, 1543, 2007 | 827, 885, 1157, 1445, 1795 |

- Time, debug, on a shared box: the millimetre loop 5.8 → 11.5 s, the
  trough cut twice 10.5 → 22.6 s; the 30 rows together 116 → 171 s at
  the default ε, 195 → 170 s at 1e-6 and 148 → 183 s at 1e-12.
- The item it was to bind is answered by PR 9281's met box, which
  reads every small loop within its budget.

## What is still owed (2026-12-22)

PRs 9281, 9288 and 9325 merged. Sites 1, 7 and 10 (`Path::at`/`tangent`)
are fixed, 8 is closed with a reason, and 3, 4, 6, 9 and `ChartPhi::over`
of site 2 are closed with their measurements. Two things keep "Done when"
unmet:

- **Site 5, `four::graph_margin`.** No PR and no section here records a
  fix or a measurement; it was planned beside site 3. On main `margin_of`
  (`crates/geom-brep/src/ssi/four.rs:850`) still takes its cofactors over
  one Jacobian box (`PairBoxes::jacobian`).
- **Site 2's composition at an order-0 box**, in the regularity sweep
  (`spline_implicit/sweep.rs:227`, the `value` closure) and the carry's
  reader (`spline_implicit/cells.rs:194`, `Reader::clears`). Both read
  `form.value(form.framed(..))` over the met `rect_box`. The row it is
  most likely to move is `the-spline-sweeps-cell-budget-is-per-piece`.

Each closes by reading the stronger enclosure, or by its measurement, as
the other sites did. The measured builds of the mean-value form
(`sectarms/enclosure-mean-value-measured`) and of site 3 are the starting
points. Re-priced M: two sites, with the pattern set by the rest.
