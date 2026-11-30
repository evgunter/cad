---
id: curve3-circle-squares-its-callers-frame
kind: issue
title: Curve3::circle squares a frame from raw directions for its callers, a Frame::new behind a second name
status: open
opened: 2026-11-23
priority: P2
cost: M
refs: [carrier-frames-the-production-mints]
---

## What

`geom::Curve3::circle(center, axis, radius, u_ref)`
(`crates/geom/src/curves/conic.rs`, `Curve3::circle`) is
`Circle::new(Frame::new(center, axis, u_ref), radius)`: the undecided
squaring of `Frame::new`, reached under another name. A sweep by
`Frame::new(` cannot see a caller of it, so narrowing or renaming
`Frame::new` leaves these mints in place. Where the squared arithmetic
can degenerate (a trim circle's seam read off a point on its axis), it
squares it into poison rather than refusing it typed. The ellipse held
on its arc (the `Ellipse` anchor constructor in `conic.rs`,
`at: Frame::new(anchor, axis, toward)`) has the same shape.

Found by the blind-spot pass of `carrier-frames-the-production-mints`'s
G1 (sweep) sweep (branch `onehome/mints-sweep`, 2026-11-23).

## The census

`#[deprecated]` was put on `Curve3::circle` locally and
`cargo check --workspace --lib --all-features` was run (2026-11-24). It
gives 43 library uses:

- **8 test fixtures** under `test-support`:
  - `geom/src/test_support.rs` (1);
  - `topo/src/test_support_fixtures.rs` (7).
- **35 production uses**:

| crate | file | sites | class |
|---|---|---|---|
| geom | `pole_form.rs` | `half_turn_curve`, `sphere_meridian` | A, A by type |
| geom-brep | `curve_face/conic_oracle.rs` | `graze` | none: under `cfg(any(test, feature = "test-support"))` already, counted only because the run had `--all-features` |
| geom-brep | `intersect.rs` | 10 | open, see below |
| geom-brep | `pair_section.rs`, `pair_section/torus.rs` | 3 | open, see below |
| step-import | `build.rs` | 2 meridians, 2 parallels, `column_circle` | B (carried), A, A |
| step-import | `normalize.rs` | the torus band's seam generator | A |
| step-import | `recognize_curve.rs` | the recognized circle | B (carried) |
| sweep | `blend/arms.rs`, `blend/open/end_face.rs`, `blend/surgery.rs` | 6 | the sweep lane's |
| topo | `offset_axial.rs` | `latitude_circle` | A |
| topo | `boolean/ops.rs` | the sphere cut's meridian arc | B (decided) |
| topo | `boolean/mod.rs` (3), `rim_wedge.rs` (1) | the `Rim` round trip | A, once `Rim` holds its frame |

**Class A** is a frame a carrier already holds: kept or moved rigidly
(`with_origin`, `reversed`, `placed`, a rigid image restated square).
**Class B** is arithmetic that can degenerate. It either carries a
decision the code already makes (a `checked_direction` that backs off),
or it is a decided mint fed the raw quantity, with a typed refusal routed
to the door's error.

## Where each site stands

**Done in `onehome/circle-held-frames`:**

- geom `pole_form::sphere_meridian` takes the axis and azimuth as held
  `UnitVec3`s and builds on `RigidMotion::squared`.
  - Import's edge-free sphere passes the frame's own axis and seam.
  - The normalize pass passes the chart's seam, or a radial it decided
    off the axis, adopted as its bits (`UnitVec3::checked`).
  - `half_turn_curve` left main with the two-half pole form.
- step-import:
  - `build.rs` `generators_through`: the meridians carry the
    `checked_direction` radial (one local `meridian` helper); the
    parallels keep the surface frame (`with_origin`).
  - `build.rs` `column_circle`: reverses by `placed(Frame::reversed)`, so
    it no longer reads `Circle::frame`.
  - `normalize.rs`: states the torus frame's own square pair.
  - `recognize_curve.rs`: carries its two `checked_direction` decisions.
- topo:
  - `offset_axial.rs` `latitude_circle` keeps the seam circle's frame,
    moved to the corner's foot.
  - `boolean/ops.rs` decides the cut arc's seam (`meridian_arc`,
    `bool_sphere_cut_arc_seam`, its refusal routed to `BooleanError`)
    and then states the frame with `RigidMotion::squared`.

**Waiting on `onehome/mints-g3` (PR 7631):** topo's four `Rim` sites.
`Rim { center, axis, radius, u_ref }` is filled from a held circle
frame (`rim_of`) and rebuilt through `Curve3::circle`. 7631 adds
`Rim::frame()` and rewrites `rim_wedge`, so after it the sites are
class A: `Rim` holds the frame.

**Open:**

- geom-brep `intersect.rs` and `pair_section` (10 A, 2 B), after 7631.
  `intersect.rs`'s two silent fallbacks (the uses at about lines 1515
  and 1701 in the census) are to be decided, not proved.
- The sweep lane's six sites.

## The narrowing

Once the production sites are gone:

- `Curve3::circle` joins `Frame::new` in `clippy.toml`
  `disallowed-methods`, with the anchored ellipse constructor alongside.
- Each library root's `#![cfg_attr(not(test), deny(clippy::disallowed_methods))]`
  makes that a production error.
- Tests and `test-support` fixtures keep the raw constructor.

The held door is `Circle::new(frame, radius)` on a frame the caller
holds, moved, or decided.
