---
id: from-f64-sites-the-split-left-on-the-bare-door
kind: issue
title: from_f64 sites the split left on the bare door: constants whose holder is an f64, and two that are none of the four
status: open
opened: 2026-11-24
priority: P2
cost: M
parent: from-f64-is-split-by-where-the-number-comes-from
---


Found by `from-f64-is-split-by-where-the-number-comes-from`, which built the four doors a constant enters by (`geom_core::Lit` and `Real::lit`, `Real::count` and `Real::count_ratio`, `geom_core::BandWidth`, `editor_core::expr::authored`) and moved the sites whose source the call site itself shows. Each site below still calls `Real::from_f64` and is listed `owed` to this row in `scripts/gates/from-f64-sites.tsv` with its function; its entry goes when the site does. The rule is `crates/geom-core/README.md` DL5.2.

Constants of one of the four sources, not moved because the number reaches the site as an `f64` some other code holds, so moving it means changing that holder's type:

- A count held as `f64`: `geom_core::spline::basis::ders_rows` (`factor`, a falling factorial accumulated in `f64`), `spline::derivative` `Vector::times` and `over` (`k`, a product of `binomial`s, which returns `f64`), `spline::projective::form_coef` (`Coef::Constant { num, den }`, `f64` fields), `geom::curves::nurbs::rational_corrections` (`binom`). The move is `binomial` and those fields as integers, entered through `Real::count`; an integer product can overflow where the `f64` one rounds, so the type is chosen with `QUOTIENT_MAX_DEGREE` in hand.
  - 2026-12-24, PR 10431: `QUOTIENT_MAX_DEGREE` is gone, and the binomials enter through one site, `spline::pieces::BinomialRow::at`, as exact `f64`s or exact sums of them. `spline::derivative`'s `whole` is the other (small factors and products through degree 56). `line_patch`'s and `contact`'s own sites went with it.
- A count ratio held as `f64`: `sweep::skin::section_parameters` (`shares`, a path sweep's `i/(stations − 1)`, a slice of `f64`).
  - 2026-12-04, PR 8169: done. The shares are `StationShares`, each a `geom_core::Share` entered through `Real::share`.
- A table of numbers the source wrote, held as `f64`: the ray schedules (`topo` `chart_region::point_in_polygon`, `solid_contain::point_in_faces`, `sphere_region::contains`, `splitting::containment::walk_schedule`, `splitting::order::in_plane_frame`, each `r.map(T::from_f64)` over a `const` table of `Vec3<f64>` that `ray_walk::walk` also reads at `f64`), and the Gauss rule of `geom_brep::props::loop_area::nurbs_vector_area`. The move is the table as `Lit`s (`half_angle::SPLITS` and `region::TARGET_SHARES` moved this way).
  - 2026-12-25, PR 11180: the Gauss rule is done. Its table is `Lit`s, each constant as the `f64` nearest it and what that leaves, so the rule encloses at `Interval`.
- A constant computed at run time: `topo::side_reader::aimed_ray` (`aim_turn()`, the golden angle's sine and cosine from `sin_cos`, which is no `const fn`), `profile::validate::point_in_loop` (`RAY_BASE + k·RAY_STEP`). Each is a `Lit` once its values are written out, or a table built in a `const`.
  - 2026-12-04, PR 8169: done. Both are tables of `Lit`s (`AIM_TURN`, `RAYS`), each pinned inside `Interval::sin_cos`'s enclosure of its angle.
- A constant handed down a helper as `f64`: `topo::solid_contain::along_half` (`f`, a fixed fraction). (`geom::surfaces::nurbs::placeholder`'s unit knots stood here; main removed the site.)
- A band, or a knob's override of it: `topo::separating::apart_along` (`2.0 * pad`). Every production caller passes `boxes::sweep_pad(band)`, and `boolean::reduce` passes `knobs.pad_override` where a test sets one, so the parameter is not a `BandWidth` until the knob is one too.

None of the four, and on no other row:

- `geom_core::Real::scale_pow2`'s default (`self * Self::from_f64(k)`): a helper that enters whatever `f64` its caller hands it. Its callers pass a subdivision's `2^-r`; the signature admits any number.
- `topo::census::ground::chart_arm` (`arm`): a bound, the certified arm of a spline chart that `ValueLanes::chart_arm` returns at `f64`, which weighs a direction's error at `T`.
- `geom::curves::banded::solve` (`l`): a dropped term's signed zero, an `f64` read off the pivot on the value channel and re-entered so the product keeps its sign.

Cost: M. No site here is a known wrong answer; each is a constant the list holds by a reviewer's word where a signature could.

## A run option's derived frame (PR 7721's fix pass)

`editor-core/src/eval/mod.rs` `ComputingTwist::at` (four sites: an axis's three components and an angle; the translation goes through the same `lift`): the frame `ComputingTwist::for_node` computes at run time from a node's ordinal and mint digest. The PR first moved them onto `expr::authored`; both reviews read them as not authored, and they are back on the bare door, `owed` here. They are a constant of the run and not of the document, so a literal at `Sym` is true of them; which class that is, is question 5 of `the-from-f64-split-leaves-five-questions-dl5-2-does-not-settle`.

2026-12-04, PR 8169: done. The second computing frame is compiled by test builds only and `ComputingTwist::at` reads the test's door (`geom_core::test_support::fixture`).

## Sites main added while PR 7721 was open (its merge of main, 2026-12-02)

Main filed these as `constant`. The plain bands and counts among main's new sites moved onto their doors in the merge (`curve_face` `escalation_reach`, `pose::culled` and `graze_reach`, `stretch::reach_toward`, `topo` `face_reading::run_clear_of_boundary`; `line_patch`'s degree, `pcurve_cache::rate`'s two counts, `loft`'s sub-arc count, `composite::walk`'s row degree and its shares, which are `Lit`s now). These stay, `owed` here:

- A count held as `f64`: `geom-brep/src/curve_face/line_patch.rs` `times` (`w`, `over`: products of `binomial`s, which returns `f64`), with the others of that kind above.
- A count ratio held as `f64`: `sweep/src/loft.rs` `segment_pieces` (`geom_brep::sub_arc_joint(k, m)`, the joint `sweep::skin` enters through `count_ratio`), and beside it `k as f64 + 0.5`, a count plus a half summed at `f64`.
  - 2026-12-04, PR 8169: done. The joint is `geom_brep::sub_arc_joint_part(k, m)`, `k/m` formed at `T`, the form the skin lays its joint at; `k + 0.5` is `T::integer(k) + T::lit(0.5)`.
- None of the four: `geom-core/src/sym/scalar.rs` `number` (`f64::from_bits(payload)`): a `Lit` node's own number, entered at the scalar by the one valuation (EX2), which numbers both `Sym`'s build (its `from_f64`, through `Sym::literal`) and the point reading's re-valuation (it was `sym/point.rs` `evaluate` and `sym.rs`'s `from_f64` before SYM's valuation unit made them one site). It is a constant by construction and no door takes a run's `f64`.

## A round corner's conic (2026-12-25, `band/round-rim-corner-carve`)

- None of the four: `sweep/src/blend/seam.rs` `Seam::conic`: over a box, a rational carrier's weight picked at the box's middle, since a carrier's weight is a point at every scalar. Where the weight's bracket is a point the scalar's own weight is kept, so a dual keeps its tangent.

## A remainder's bound (2026-12-26, PR 11645)

- None of the four: `geom-core/src/sym.rs` `Sym::left_out`: the greatest size of the bound's ends over the box, read off the door and entered at the lane's scalar as the size of an opaque remainder. `Real::from_bound` is a margin's alone, and no other door takes a bound.
