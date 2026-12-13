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

## Census (as of the branch `ux/failure-at-site`'s merge base)

Pattern A, a unit written after a formatted number
(`\{[^}"]*\} m\b`, `\} m[ ,.)]`, `\} rad\b`): 157 lines.

- `crates/geom-brep/src/ssi.rs`: 32
- `crates/geom-brep/src/certify.rs`: 14
- `crates/geom-brep/src/offset_fit.rs`: 11
- `crates/geom-brep/src/edge_nurbs.rs`: 10
- `crates/geom-brep/src/pcurve_cache.rs`: 9
- `crates/geom-brep/src/ssi/enclose.rs`: 6
- `crates/geom-brep/src/curve_face/ellipse_torus.rs`: 5
- `crates/geom-brep/src/ssi/exhaust.rs`: 5
- `crates/geom-brep/src/curve_face/spline_face/crossing_parameter_rows.rs`: 4
- `crates/geom-brep/src/curve_face/conic_quadric/in_band_sweep.rs`: 4
- `crates/geom-brep/src/pcurve_cache/closed_image_rows.rs`: 4
- `crates/geom-brep/src/offset_meters.rs`: 4
- and 29 more files

Pattern B, a recourse written as prose (`Recourse: ` literals and
`*_RECOURSE: &str` constants): 170 lines.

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
- and 6 more files

**What the patterns cannot match.** A unit written by a separate
`write_str`, a `concat!`, or a helper (`Measured`, `ClassifiedMargin`'s
`Display`, `{:e}` margins with no unit word: 795 `{:e}` lines
here, the second pass); a recourse built from `format!` pieces with no
`Recourse:` literal; and test-module messages, which the patterns count
and which are no refusal (triage drops them). The counts are a census,
not a hit list of defects.

## What to do

Per decision: tell its numbers through `geom_core::Told`, write its story
apart (`fn story(&self) -> Option<geom_core::Story<L>>`, `L` the
decision's closed lever set), and have `editor-core` resolve the levers
(`NodeError::failure`). `scripts/gates/told-quantity-fields.uncovered`
lists the crate until its number arms are done (TOLD's
`patherror-display-renders-float-noise`, step 3, is the number half).
