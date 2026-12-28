---
id: f64-data-left-lifted-when-the-built-at-t-unit-closed
kind: issue
title: f64 data still lifted through from_computed after f64-built-data-is-built-at-t closed: the cell walks' origin and knots, a test fixture, the tour demos
status: open
opened: 2026-11-23
priority: P2
cost: M
parent: from-computed-claims-a-zero-tangent-at-a-dual
---


Found by `a-solved-value-the-body-stores-is-admitted-by-its-check` (PR 7651), whose gate `scripts/gates/from-computed-sites.sh` lists every `from_computed` caller; each site below is listed `owed` to this row in `scripts/gates/from-computed-sites.tsv` with its function, and its entry goes when the site does. The rule is `crates/geom-core/README.md` DL5.2.

Data built whole at `f64` is built at `T` (DL5.2's third row). `f64-built-data-is-built-at-t` closed on PR 7292 having built the loft and the skin at `T`; its own note named the first two groups below and its close left them, and its close says the demos build at `T`, which they do not yet. So they are reopened here rather than on the closed row.

- The twin cell walks' translation origin: `topo::spline_trim::bezier_cells` and `geom_brep::pcurve_cache::spline_incidence::Net::of` (`centre`, 3 each).
- `topo::spline_trim` `Patch::surface`'s knots `(a, b)`: a cell's own parameter rectangle (2).
- `topo` `test_support_fixtures::cyl_wall_sheet_tilted`: test support compiled into the library, `f64` data lifted (7).
- The tour demos: `lily.rs` (14), `klein.rs` (2), `projectbox.rs` (2), `f64` frames and points a demo lifts into its scalar.

Cost: M. The demos are a consumer's spelling: build them at `T` through the public doors.

**A third cell walk lifts a place** (2026-11-25, `inside/ray-spline-face-arm`'s
fix pass): `geom-brep/src/curve_face/line_patch.rs`'s `Walk::gradient_boxes`
scales each part's quotient-rule numerator boxes by `1/(u1 − u0)` and
`1/(v1 − v0)`, its rectangle's widths, so the boxes of a region grown across
knot lines are met at the chart's own parameters. The widths are places,
lifted through `from_computed`; listed in `scripts/gates/from-computed-sites.tsv`
under this row.

## Data lifted through `from_f64`, 2026-11-24

Found by `from-f64-is-split-by-where-the-number-comes-from`, which read every `from_f64` site against DL5.2's four sources; each is listed `owed` to this row in `scripts/gates/from-f64-sites.tsv`, where the old list filed it as a constant.

- `sweep::skin` `minted` (two) and `stated_knots`: a path sweep's path (control net, knots, weights) and each station's roll reference, `f64` data mapped into the lane, and the averaged knots of its shares.
- `geom_core::linalg::rigid_motion` `squared_as_stated`: a frame minted at `f64` from stated points and mapped into the scalar.
- `geom_core::spline::basis` `Lifted::at` and `spline::knots::knot_difference`: a knot of a bare `KnotVector`, which holds no value in a scalar.
- `geom_brep::pcurve_cache::own_interval` (`a`, `b`): a net's knot-domain ends read off its bare `KnotVector`.
- `geom_brep::edge_nurbs::on_carrier_domain` (`*w`): the weights of an `f64` image lifted beside knots that enter through `from_computed`.

**`geom_core::lift::Embed`** (2026-12-02, PR 7721's merge of main): the sealed lift `map_scalar` takes to carry an `f64` carrier or surface into a scalar is `U::from_f64` as a value, so every datum of the geometry enters as a constant. Listed `owed` to this row (`geom-core/src/lift.rs` `of`); its callers add no site of their own.

## After `boxfinish/two-doors` (2026-12-13)

The closure doors these sites called (`map_scalar`) are gone, and no door embeds `f64` geometry into a dual. Each site below still owes its marker to this row; this is what each one calls now.

- `sweep::skin` `minted`: rebuilds the path at `T` through the validating constructors, `NurbsCurve3::new` over `Knots::map(T::from_f64)`, each control point's `Point3::map(T::from_f64)` and each weight's `T::from_f64`. The marker is unchanged.
- `geom_core::linalg::rigid_motion` `squared_as_stated`: reads its `f64`-minted frame into `T` by the motion's private walk (`walk_by(T::from_f64)`), the read a stored frame takes. The marker is unchanged.
- `geom_core::lift::Embed`: compiled in test builds only. No shipped code embeds through it, and its marker now covers fixture maps alone.

### Leaf maps whose target can be a dual (2026-12-13, two-doors' sweep)

`two-doors` kept the closure maps on types that hold no witness (`Point2/3`, `Vec2/3`, `Mat3`, `Affine3`, `Arc2`, arrays, options). Swept: `.map(` with a scalar constructor as its argument, in production code (test modules dropped). The list below is the sites whose target is a generic scalar, so it can be a dual. Each is a constant entering a dual with no door saying why. Most already carry a `from_f64` or `from_computed` marker naming their own row; they are listed here as evidence.

- topo: `sphere_region` `contains`; `solid_contain` `point_in_faces`; `link` `lowest_on`; `splitting/order` `in_plane_frame`; `splitting/containment` `walk_schedule`; `pcurves/mint` `computed_foot`.
- sweep: `skin` `minted` (3, this row); `blend/reach` `new`, `prism_inside`, `band_reach`.
- geom-brep: `edge_nurbs` `on_carrier_domain`; `ssi/certify` `certificate` (the tube's rung).
- demos/tour: `klein` `swept_loop` (2); `lily` `tube_arc` (2), `lantern` (3), `roll_the_mouth` (2), `bud` (3), `leaf` (3), `blade_station` (3), `ball`; `projectbox` `spring` (2). These are this row's tour demos.
- Into a dual by name: editor-core `analysis` `axis` (`Dual::constant`).
- Test-support code in `src`, not shipped: profile `validate` `lift` (4) and sweep `loft` `f64_body_held_as_points`, both through `test_support::fixture`.

## The tour's sites are done (2026-12-23, PR 10030)

The scenes build their frames at their own scalar, and no scene calls `from_computed`. What still enters by `from_f64` is owed to other rows, each marked at its site: a path's start in `klein` and `projectbox` (`work/lathe/sweep-body-makes-every-caller-derive-its-start-frame.md`), and the blade's eased share in `lily` (`an-eased-roll-has-no-power-at-the-scalar`). The kernel's sites above stand.

## What is left (2026-12-24, `scalar/the-easy-owed-re-entries`)

Done: `Net::of` (its translation origin is a place, `read_about`),
`cyl_wall_sheet_tilted` and `Embed::of` (the test door),
`Walk::gradient_boxes` (the widths' ends are places, `cut_width`),
`squared_as_stated` (`Real::stated_frame`: only `Interval` mints at `f64` and
encloses), the bare-vector basis (`f64` only; every other scalar reads its
held knots), `knot_difference` (the concrete `Interval`), `own_interval` (the
net's held knots) and `edge_nurbs`' weights (a weight of 1 is the constant;
any other is a solved value of the fit beside its knots).

Left:

- `topo/src/spline_trim.rs`, three marks: `scalar/a-spline-faces-side-is-read-at-a-point`
  rebuilds that file.
- `sweep::skin` `minted`, two marks. The path is an `f64` curve the public
  door takes (`crates/sweep/README.md` `[sweep.frame]` calls it a constant
  of the model), and each roll reference is selected at `f64` from it. So
  the numbers are right as they stand for a path that no parameter moves,
  and no door names that source: `Real::lit` takes a literal. Either the
  path door takes the path at `T`, with the roll's selection read on its
  value, or a constant `f64` curve gets a door of its own. That is a choice
  of the sweep's public surface.
