---
id: the-spline-chart-cell-walk-is-written-twice
kind: issue
title: The spline chart's Bézier cell walk is written twice, in geom-brep and topo
status: open
opened: 2026-11-04
priority: P3
cost: M
---


Filed by `pcert/spline-chart-incidence`. `geom-brep/src/pcurve_cache/spline_incidence.rs`
(a carrier's incidence on a spline chart) and `topo/src/spline_trim.rs`
(a point against a spline face's trim, and the cells the boolean's carrier walk
in `topo/src/spline_region.rs` reads) each cut the chart into Bézier cells and walk them
by a hull lower bound and a chart-point upper bound. Differences worth one home:

- Both cuts now refine the homogeneous net through the kernel's insertion plans
  in the scalar (`refined`: `plan_inputs::refine_plan` +
  `CurvePlan::apply_homogeneous`), each with its own copy of `refined`.
- topo's `Patch::extent` reads `value_channel`, NaN for a wide cell, so at
  `Interval` a kept cell would be a leaf at depth 0 (read, not run).
- geom-brep's floor adds the slab bound. Both now charge the cut's `f64`
  rounding, and the charge is **written twice**: `splice/spline-region-charge`
  (`work/splice/spline-region-decides-off-the-carrier-on-an-uncharged-f64-box-floor.md`)
  copied `Control`, `blend`, `refined`, `point_rounding` and the floor's
  `rounding_charge` into `topo/src/spline_region.rs` (now `topo/src/spline_trim.rs`) instead of moving
  them to one home, because a live PCERT branch
  (`pcert/spline-certificate-door`) was editing `spline_incidence.rs` at the
  time. topo's copy also charges the trim's pieces (`Piece::bbox`) and holds
  its cells about the control box's middle, as geom-brep's does. topo's cut now
  runs through the kernel's insertion plans, not `refine_knots`.
- The caps drift: geom-brep's walk halves a cell across its longer way up to 96
  times and visits 4096 cells a sample (`CELL_DEPTH`, `CELL_VISITS`); topo's
  quarters up to 48 times and visits 8192 (its `CELL_DEPTH`, `CELL_VISITS`).

Every home of a cell cut or a cell hull a single home would take in (review
fix Y12, PR 6498):

- `geom-brep/src/pcurve_cache/spline_incidence.rs`: `Net::of`, `refined`,
  `Cell::split`, the floor (box and slab) and its `f64` charge;
- `topo/src/spline_trim.rs`: `bezier_cells`, `refined`, `blend`,
  `point_rounding`, `Patch::split`, `Patch::floor`, and the trim's `Piece`;
- `geom-brep/src/patch_bound.rs`: `patch_cells`, `patch_cells_across_creases`,
  `patch_cells_refined` (an `f64` chart's partials per cell);
- `geom-core/src/spline/compose/patch.rs`: `PatchSpans::decompose`, one
  interval channel per cell;
- `geom-brep/src/ssi/enclose.rs`: `NurbsBoxes`;
- the refinement routes: `geom_core::spline::RingRefinement` and
  `refine_plan_homogeneous` + `CurvePlan::apply_certified` (one `Interval`
  channel), and `plan_inputs::refine_plan` + `CurvePlan::apply_homogeneous` (any
  scalar).

Move the cells, the cut and the floor to one home in geom-brep and read them from
both.

2026-11-14 (`tesslane/spline-ring-door`): topo's cells (`bezier_cells`, `Patch`, `refined`, `blend`, `point_rounding`) and the trim's `Piece` now live at the crate root, `topo/src/spline_trim.rs`, beside the trim that meters by them; the boolean's carrier walk reads them from there. Their one home in geom-brep is still this row's.

**Note from `a-place-is-an-f64-argument-answered-on-the-value-channel` (PR 7250).** The two `refined` copies answer an inserted knot the held runs do not hold differently: `spline_trim`'s enters it as a computed value (`T::from_computed(v)`), `spline_incidence`'s as NaN, the poison. Both are right for their callers: `spline_incidence` inserts only the chart's own breakpoints, so an unheld knot there is a defect and poisons the row; `spline_trim`'s is also called by `bezier_pieces`, which inserts a pcurve image's span ends `a`, `b`, places the image is cut at. One home has to keep that difference as a parameter (held breakpoints only, or breakpoints and cut points). Both walks now run only at a scalar that carries no tangent (`Decide<Value = T>`), with their places handed to `eval_at`.

**Note from `oneround/spline-control-rounding`.** The control point's rounding is no longer part of what is copied: both walks carry it as `geom_core::running::Tracked` (one `step` for a blend, one `dehomogenized` read out of homogeneous form, one `ratio` for an insertion's knot ratio), and `point_rounding` is gone from both. What is still written twice is the walk itself: `Control`, `blend` (now a one-line map of `Tracked::step`), `refined`, the cell split and the floor.

## A third reader takes geom-brep's cut, not a third copy (2026-11-25, `inside/ray-spline-face-arm`)

The line × spline patch arm (`geom-brep/src/curve_face/line_patch.rs`,
point containment's ray test) cuts its chart through
`spline_incidence`'s cut, now factored out of `Net::of` as `Cut::of`
(any `T: Decide`, held about a centre the caller names, the `f64`
rounding bound carried only where asked) and `Cell::split_at` /
`Cell::restricted` (a cut at a literal fraction or a place, the place
stepped in `split_at`, listed as a place step). The arm reads the cells'
nets and carries no floor or charge. `topo/src/spline_trim.rs`'s
`bezier_cells` / `Patch` are still the second copy: the trim's placement
meters by them on the chart's value view. The one home this row asks for
is still owed; the arm is one more reader of geom-brep's copy.

**The Bernstein algebra on a cell is written three times as well**
(2026-11-25, `inside/ray-spline-face-arm`'s review). Beside the cut,
the arm carries its own tensor-product product and partial derivative
at the scalar `T` (`geom-brep/src/curve_face/line_patch.rs`:
`Form::times`, `Form::derivative`, for its cone test's quotient-rule
numerators). The same algebra is
`geom_core::spline::compose::PatchSpans::mul` (`compose/patch.rs:458`,
cellwise, `Interval` only) and the row forms of
`geom-brep/src/curve_face/composite.rs:607-640` (`binomial`,
`derivative`, `product`, `Interval` only, with its own exact integer
`binomial` beside `geom_core::spline::pieces::binomial`, which the arm
reads). None is generic over the scalar but the arm's, which is why it
did not reuse one. One home is a generic tensor form in `geom-core`'s
`spline` read by all three.

## Both copies lose the drift alike (2026-12-11, `oneround/spline-drift`)

The two copies were changed the same way in one PR: `Tracked` and
`Carry` are gone, each `Control` is a plain `[T; N]`, each `blend` is a
one-line map of the kernel's one step (`SpanLocate::homogeneous_step`),
each split takes a plain `f64` fraction, and each floor is its box gap
(geom-brep's also its slab gap) at every scalar, with no `f64` charge.
topo's trim pieces are now held about the chart domain's middle as
per-channel enclosures (`Trim::origin`, `Piece::bbox` the hull of the
nodes' enclosures). What is still written twice is the walk itself:
`Control`, `blend`, `refined`, the cell split and the floor; the caps'
drift stands as above.

## The copies moved together again (2026-12-18, PR 9012's fix pass)

PR 9012 edited both copies by hand in parallel (`Patch::split`,
`restricted`, `bezier_cells`, `refined`, `refined_by_plans` against
`Cell::split_at`, `restricted`, `Cut::of`, `refined`,
`refined_by_scan`), and its review found the weight guard ("a weight not
shown positive is the poison") unpinned in both copies at once
(`Patch::floor` and `bezier_cells`; `Net::floor`). The fix pass pins it
with one row per copy
(`spline_region::rows::a_cell_with_a_weight_not_shown_positive_has_no_floor_and_its_chart_no_cells`,
`spline_incidence::rows::a_cell_with_a_weight_not_shown_positive_has_no_floor`):
two rows for one guard, which one home would make one.

**The floors differ again** (2026-12-23, `pcert/folded-chart-incidence`).
geom-brep's floor now reads two slabs beside the box, the second across a
cell's longer diagonal: on a chart whose parameter directions run nearly
parallel, the box and the first slab alone spent the whole visit cap on cells
beside the sample's. topo's `Patch::floor` reads the box only, so its walk
keeps at least as many such cells and should end unsettled there too (read,
not run). One home gives topo both slabs.
