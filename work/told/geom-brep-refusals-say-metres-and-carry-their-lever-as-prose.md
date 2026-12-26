---
id: geom-brep-refusals-say-metres-and-carry-their-lever-as-prose
kind: issue
title: geom-brep's refusals format metres themselves and carry their lever as prose: the census after the failure value's first unit
status: open
opened: 2026-12-13
priority: P2
cost: M
refs: [a-failure-reads-in-kernel-vocabulary]
---


## Finding

The first unit of `a-failure-reads-in-kernel-vocabulary` made a node's
failure one value (`editor_core::Failure`): a headline and an account
written once per decision in the kernel (`geom_core::Story`), told
quantities kept unformatted into `editor-core`'s `Sentence`
(`Run::Told`), and the levers as data (`FailureLever`), offered by the
viewer's `recourse` map. It did two decisions: the blend clearance screen
and the profile junction cusp. This row is `geom-brep`'s share of the rest,
as the item asks: refusals that format a length or angle with a unit
word themselves, and refusals whose recourse is prose a door cannot offer.

## Census (at `ux/failure-at-site`'s head, 2026-12-13)

Pattern A, a unit written after a formatted number
(`\{[^}"]*\} m\b`, `\} m[ ,.)]`, `\} rad\b`): 158 lines, of
which 41 sit in a test module (after the file's first
`#[cfg(test)]`) and are no refusal. The 117 production lines:

- `crates/geom-brep/src/certify.rs:1028`
- `crates/geom-brep/src/certify.rs:1035`
- `crates/geom-brep/src/certify.rs:1120`
- `crates/geom-brep/src/certify.rs:1132`
- `crates/geom-brep/src/certify.rs:1141`
- `crates/geom-brep/src/certify.rs:1601`
- `crates/geom-brep/src/certify.rs:1611`
- `crates/geom-brep/src/certify.rs:1621`
- `crates/geom-brep/src/curve_face/circle_torus/shallow_sweep.rs:274`
- `crates/geom-brep/src/curve_face/circle_torus/shallow_sweep.rs:376`
- `crates/geom-brep/src/curve_face/composite/crossing_parameter_rows.rs:568`
- `crates/geom-brep/src/curve_face/composite/rows.rs:90`
- `crates/geom-brep/src/curve_face/conic_quadric/circle_sphere_rows.rs:214`
- `crates/geom-brep/src/curve_face/conic_quadric/circle_sphere_rows.rs:226`
- `crates/geom-brep/src/curve_face/conic_quadric/ellipse_rows.rs:423`
- `crates/geom-brep/src/curve_face/conic_quadric/in_band_sweep.rs:541`
- `crates/geom-brep/src/curve_face/conic_quadric/in_band_sweep.rs:556`
- `crates/geom-brep/src/curve_face/conic_quadric/in_band_sweep.rs:642`
- `crates/geom-brep/src/curve_face/conic_quadric/in_band_sweep.rs:730`
- `crates/geom-brep/src/curve_face/conic_quadric/shallow_sweep.rs:309`
- `crates/geom-brep/src/curve_face/plane_crossing.rs:86`
- `crates/geom-brep/src/curve_face/spline_face/crossing_parameter_rows.rs:133`
- `crates/geom-brep/src/curve_face/spline_face/crossing_parameter_rows.rs:269`
- `crates/geom-brep/src/curve_face/spline_face/crossing_parameter_rows.rs:310`
- `crates/geom-brep/src/curve_face/spline_face/crossing_parameter_rows.rs:315`
- `crates/geom-brep/src/curve_face/spline_face/past_end_rows.rs:88`
- `crates/geom-brep/src/curve_face/spline_face/past_end_rows.rs:106`
- `crates/geom-brep/src/curve_face/spline_face/past_end_rows.rs:134`
- `crates/geom-brep/src/curve_face/window_rows.rs:652`
- `crates/geom-brep/src/curve_face/window_rows.rs:1073`
- `crates/geom-brep/src/curve_pair/order_rows.rs:1416`
- `crates/geom-brep/src/curve_pair/order_rows.rs:1420`
- `crates/geom-brep/src/curve_pair/thin_far_rows.rs:187`
- `crates/geom-brep/src/edge_nurbs.rs:692`
- `crates/geom-brep/src/edge_nurbs.rs:722`
- `crates/geom-brep/src/edge_nurbs.rs:737`
- `crates/geom-brep/src/edge_nurbs.rs:745`
- `crates/geom-brep/src/edge_nurbs.rs:753`
- `crates/geom-brep/src/edge_nurbs.rs:761`
- `crates/geom-brep/src/edge_nurbs.rs:773`
- `crates/geom-brep/src/edge_nurbs.rs:3076`
- `crates/geom-brep/src/edge_nurbs.rs:3089`
- `crates/geom-brep/src/edge_nurbs.rs:3091`
- `crates/geom-brep/src/intersect/conic_arc.rs:247`
- `crates/geom-brep/src/offset.rs:290`
- `crates/geom-brep/src/offset.rs:302`
- `crates/geom-brep/src/offset_fit.rs:352`
- `crates/geom-brep/src/offset_fit.rs:354`
- `crates/geom-brep/src/offset_fit.rs:830`
- `crates/geom-brep/src/offset_fit.rs:831`
- `crates/geom-brep/src/offset_fit.rs:860`
- `crates/geom-brep/src/offset_fit.rs:861`
- `crates/geom-brep/src/offset_fit.rs:879`
- `crates/geom-brep/src/offset_fit.rs:888`
- `crates/geom-brep/src/offset_fit.rs:890`
- `crates/geom-brep/src/offset_fit.rs:901`
- `crates/geom-brep/src/offset_fit.rs:902`
- `crates/geom-brep/src/pair_section.rs:3361`
- `crates/geom-brep/src/pair_section.rs:3386`
- `crates/geom-brep/src/pair_section.rs:3387`
- `crates/geom-brep/src/pair_section/spline_implicit/curved/rows.rs:237`
- `crates/geom-brep/src/pair_section/spline_implicit/rest_rows.rs:626`
- `crates/geom-brep/src/pair_section/spline_implicit/rest_rows.rs:693`
- `crates/geom-brep/src/pair_section/spline_implicit/sweep/rows.rs:253`
- `crates/geom-brep/src/pair_section/spline_implicit/sweep/rows.rs:451`
- `crates/geom-brep/src/pair_section/spline_implicit/sweep/rows.rs:488`
- `crates/geom-brep/src/pcurve.rs:93`
- `crates/geom-brep/src/pcurve_cache/analytic_image_rows.rs:344`
- `crates/geom-brep/src/pcurve_cache/analytic_image_rows.rs:1019`
- `crates/geom-brep/src/pcurve_cache/analytic_image_rows.rs:1031`
- `crates/geom-brep/src/pcurve_cache/closed_image_rows.rs:265`
- `crates/geom-brep/src/pcurve_cache/closed_image_rows.rs:305`
- `crates/geom-brep/src/pcurve_cache/closed_image_rows.rs:996`
- `crates/geom-brep/src/pcurve_cache/closed_image_rows.rs:1035`
- `crates/geom-brep/src/pcurve_cache/general_climb_rows.rs:293`
- `crates/geom-brep/src/pcurve_cache/general_climb_rows.rs:377`
- `crates/geom-brep/src/pcurve_cache/placement_rows.rs:1133`
- `crates/geom-brep/src/pcurve_cache/projected/old_formula_rows.rs:192`
- `crates/geom-brep/src/ssi.rs:849`
- `crates/geom-brep/src/ssi.rs:854`
- `crates/geom-brep/src/ssi.rs:879`
- `crates/geom-brep/src/ssi.rs:914`
- `crates/geom-brep/src/ssi.rs:915`
- `crates/geom-brep/src/ssi.rs:920`
- `crates/geom-brep/src/ssi.rs:921`
- `crates/geom-brep/src/ssi.rs:926`
- `crates/geom-brep/src/ssi.rs:927`
- `crates/geom-brep/src/ssi.rs:963`
- `crates/geom-brep/src/ssi.rs:964`
- `crates/geom-brep/src/ssi.rs:980`
- `crates/geom-brep/src/ssi.rs:992`
- `crates/geom-brep/src/ssi.rs:997`
- `crates/geom-brep/src/ssi.rs:1007`
- `crates/geom-brep/src/ssi.rs:1015`
- `crates/geom-brep/src/ssi.rs:1020`
- `crates/geom-brep/src/ssi.rs:1027`
- `crates/geom-brep/src/ssi.rs:1033`
- `crates/geom-brep/src/ssi.rs:1042`
- `crates/geom-brep/src/ssi.rs:1050`
- `crates/geom-brep/src/ssi.rs:1066`
- `crates/geom-brep/src/ssi.rs:1080`
- `crates/geom-brep/src/ssi.rs:1091`
- `crates/geom-brep/src/ssi.rs:1105`
- `crates/geom-brep/src/ssi.rs:1114`
- `crates/geom-brep/src/ssi.rs:1150`
- `crates/geom-brep/src/ssi.rs:1162`
- `crates/geom-brep/src/ssi.rs:1187`
- `crates/geom-brep/src/ssi.rs:1325`
- `crates/geom-brep/src/ssi.rs:1330`
- `crates/geom-brep/src/ssi.rs:1331`
- `crates/geom-brep/src/ssi/boundary.rs:177`
- `crates/geom-brep/src/ssi/boundary.rs:182`
- `crates/geom-brep/src/ssi/exhaust.rs:226`
- `crates/geom-brep/src/ssi/exhaust.rs:230`
- `crates/geom-brep/src/ssi/exhaust.rs:233`
- `crates/geom-brep/src/ssi/exhaust.rs:305`
- `crates/geom-brep/src/ssi/exhaust.rs:519`


Pattern B, a recourse written as prose (`Recourse: ` literals and
`*_RECOURSE: &str` constants): 170 lines, by file. Each is a
lever said in words, which a door cannot offer:

- `crates/geom-brep/src/certify.rs`: 56
- `crates/geom-brep/src/recourse.rs`: 34
- `crates/geom-brep/src/ssi.rs`: 25
- `crates/geom-brep/src/offset_fit.rs`: 11
- `crates/geom-brep/src/props/mod.rs`: 9
- `crates/geom-brep/src/intersect.rs`: 6
- `crates/geom-brep/src/patch_bound.rs`: 5
- `crates/geom-brep/src/pcurve_cache.rs`: 5
- `crates/geom-brep/src/offset_meters.rs`: 4
- `crates/geom-brep/src/nurbs_iso.rs`: 3
- `crates/geom-brep/src/offset.rs`: 3
- `crates/geom-brep/src/dihedral.rs`: 2
- `crates/geom-brep/src/ssi/march.rs`: 2
- `crates/geom-brep/src/edge_nurbs.rs`: 1
- `crates/geom-brep/src/chart_singularity.rs`: 1
- `crates/geom-brep/src/pcurve.rs`: 1
- `crates/geom-brep/src/pcurve_cache/ellipse_lane_rows.rs`: 1
- `crates/geom-brep/src/ssi/exhaust.rs`: 1

**What the patterns cannot match.** A unit written by a separate
`write_str`, a `concat!`, or a helper (`Measured`, `ClassifiedMargin`'s
`Display`, a `{:e}` margin with no unit word); a recourse built from
`format!` pieces with no `Recourse:` literal. The first-`#[cfg(test)]`
split misfiles a production item written after a file's test module.

## What to do

Per decision: tell its numbers through `geom_core::Told`, write its story
apart (`fn story(&self) -> Option<geom_core::Story<L>>`, `L` the
decision's closed lever set), and have `editor-core` resolve the levers
(`NodeError::failure`). `scripts/gates/told-quantity-fields.uncovered`
lists the crate until its number arms are done (TOLD's
`patherror-display-renders-float-noise`, step 3, is the number half).

## Merged from ssi-payloads-print-round-numbers-in-exponent-form

`SsiError`'s `Display` and `ssi/exhaust.rs` print with `{:e}`, so a round number reads as "3.125e0 m step" or "2e0 m per chart unit". Telling them through `Told` fixes it. The pins beside `SsiError::TraceUnresolved` and in `crates/geom-brep/tests/exhaust_lane_meters.rs` move with it, and the latter's substring anchors were chosen against the exponent form ("5e-1 m" inside "2.5e-1 m").

## Read 2026-12-26 (nothing run)

How many of the 117 "production" lines are production: about 75. 40 sit in files that are themselves modules declared under `#[cfg(test)]` (the `*_rows.rs` and `rows.rs` files, and both `shallow_sweep.rs` and `in_band_sweep.rs`), which the first-`#[cfg(test)]` split cannot see. Two more were in `pcurve_cache/general_climb_rows.rs`, which is no longer there.

The rest, by file: `ssi.rs` 32, `offset_fit.rs` 11, `edge_nurbs.rs` 10, `certify.rs` 8, `ssi/exhaust.rs` 5, `pair_section.rs` 3, `offset.rs` 2, `ssi/boundary.rs` 2, `pcurve.rs` 1, `intersect/conic_arc.rs` 1. I checked each file's module declaration, and did not open each line. So `ssi.rs` is by far the largest single piece, and the merged exponent-form finding is in it.

In Pattern B, `pcurve_cache/ellipse_lane_rows.rs` is a test module too.
