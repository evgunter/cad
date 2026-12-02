---
id: curve3-circle-squares-its-callers-frame
kind: issue
title: Curve3::circle squares a frame from raw directions for its callers, a Frame::new behind a second name
status: closed
opened: 2026-11-23
closed: 2026-12-01
priority: P2
cost: M
refs: [carrier-frames-the-production-mints]
---

## What

`geom::Curve3::circle(center, axis, radius, u_ref)`
(`crates/geom/src/curves/conic.rs`, `Curve3::circle`, about line 1138)
is `Circle::new(Frame::new(center, axis, u_ref), radius)`: the
undecided squaring of `Frame::new`, reached under another name. A sweep
by `Frame::new(` cannot see a caller of it, so narrowing or renaming
`Frame::new` leaves these mints in place, each still squaring arithmetic
that can degenerate (a trim circle's seam read off a point on its
axis) into poison rather than refusing typed. The ellipse held on its
arc (`Ellipse` anchor constructor, `conic.rs` about line 746,
`at: Frame::new(anchor, axis, toward)`) is the same shape.

Found by the blind-spot pass of `carrier-frames-the-production-mints`'s
G1 (sweep) sweep (branch `onehome/mints-sweep`, 2026-11-23).

## The census

`#[deprecated]` was put on `Curve3::circle` locally and
`cargo check --workspace --lib --all-features` was run (2026-11-24). It
gives 43 library uses:

- **8 `test-support` fixtures:** `geom/src/test_support.rs` (1) and
  `topo/src/test_support_fixtures.rs` (7).
- **35 production uses:**

| crate | sites | class | where it stands |
|---|---|---|---|
| geom | `pole_form::sphere_meridian` | carry, then square | done (PR 7935); `half_turn_curve` left main with the two-half pole form |
| geom-brep | `curve_face/conic_oracle.rs` `graze` | none | already under `cfg(any(test, feature = "test-support"))`, counted only because of `--all-features` |
| geom-brep | `intersect.rs` (10), `pair_section.rs` and `pair_section/torus.rs` (3) | 10 A, 2 B | done (`onehome/circle-held-frames-geom-brep`); the two fallbacks decided through `frame_seam` |
| step-import | `build.rs`: 2 meridians, 2 parallels, `column_circle`; `normalize.rs` torus seam; `recognize_curve.rs` | B carried, A, A, A, B carried | done (PR 7935) |
| sweep | `blend/arms.rs` and `blend/surgery.rs` (5) | 4 A, 1 B | the sweep lane's (`onehome/circle-held-frames-sweep`); `blend/open/end_face.rs:205` already decided by PR 7625 |
| topo | `offset_axial.rs` `latitude_circle` | A | done (PR 7935) |
| topo | `boolean/ops.rs`, the sphere cut's meridian arc | B, decided | done (PR 7935): `meridian_arc`, `bool_sphere_cut_arc_seam` |
| topo | `boolean/mod.rs` (2), `rim_wedge.rs` `classify_shared_rim` | the frame the rim holds | done (`onehome/circle-held-frames-geom-brep`): `Rim::circle` |

**Class A** is a frame a carrier already holds, kept or moved rigidly
(`with_origin`, `placed(Frame::reversed)`, `rolled`). **Class B** is
arithmetic that can degenerate. Either it carries a decision the code
already makes, or it is a decided mint fed the raw quantity, with its
refusal routed to the door's typed error.

**The sweep sites**, as the G1 sweep's blind-spot pass found them:

- `blend/arms.rs` `plane_sphere_blend`, the two trim circles. Their
  seam is the torus's decided `u_ref`, so the squaring re-squares a
  frame's axes: class A.
- `blend/arms.rs` `Meridian::blend`'s trim closure (seam `±radial` by
  `ring_radius`'s undecided `unit_sign`) and `chamfer_frustum`'s trim
  closure (seam the sheet's radial). Both re-place the meridian's
  decided frame, so they are class A once the sign is a `select_le_zero`.
- `blend/surgery.rs` `attach_contact`'s arc arm,
  `Curve3::circle(center, n, radius, u)` with `u = flat(p0)`: a direction
  read back off a stored vertex, the class
  `band/a-blend-arcs-seam-reference-is-read-off-its-vertex-less-its-centre`
  already names. Class B.

**The `Rim` sites.** A rim is read from a circle's frame through
`rim_of`, which states its centre, axis and seam to `Rim::about`. That
mints the rim's frame once (`squared_about_stated`), so it is not the
circle's own bit for bit: over 2,000 oblique frames, 1,884 differ. The
three sites build on that one frame (`Rim::circle`) rather than
re-squaring it at each. Neither class names this exactly: it is one
decided mint, read alike at every site. (`rim_wedge.rs`'s two other
uses are under `cfg(test)`.)

**`intersect.rs`'s two silent fallbacks** are decided: one `frame_seam`
helper whose escalation routes to `SectionError::Escalated`, its in-band
tie-break kept.

## The narrowing

**First half, done** (`onehome/narrow-frame-mints`): `Frame::new`, `Curve3::circle` and `Ellipse::anchored` are in `clippy.toml`'s `disallowed-methods`, each with the door to use. Each library root's `#![cfg_attr(not(test), deny(clippy::disallowed_methods))]` makes a production use an error. Tests and `test-support` fixtures keep the raw constructors, under an `allow` on each fixture module and an `#[expect]` on the two fixtures in production files. One library use stands outside them, under an `#[expect]` on its row: `geom_brep::newell_plane`, which is test-support, compiled only under `cfg(any(test, feature = "test-support"))` (`work/onehome/newell-plane-squares-its-normal-and-reference-undecided.md`).

**Second half, done** (`onehome/decided-mint-stated-read`): the inline spelling `Frame::of_motion(&RigidMotion::squared(..))` is `Frame::new` under another name, and the ban does not see it. Each site carries or decides its directions. The census of production sites:

- `geom/src/pole_form.rs` `sphere_meridian`;
- `geom-brep/src/intersect.rs` `section_circle` (plane × sphere, sphere × sphere, plane × torus's meridians);
- `step-import/src/build.rs` `meridian`;
- `step-import/src/recognize_curve.rs`, the recognized circle;
- `topo/src/boolean/ops.rs`, two: `meridian_arc` and the frame below it;
- `topo/src/boolean/trace.rs`, one;
- `topo/src/splitting/containment.rs`, one;
- `topo/src/splitting/mod.rs`, one;
- `topo/src/ring_path.rs`, three: `great_circle`, `parallel` and the crest meet's plane;
- `topo/src/injective.rs` `pose_frame`.

`trace.rs`, `meridian_arc` and the recognized circle decide their directions, and go through the decided mints (`RigidMotion::from_axis_and_reference`, `from_aim_and_reference`), which now build the frame as `RigidMotion::squared` does, its stated-point read at an enclosure scalar kept. The rest hold an axis the caller already settled, and state the frame about it with `RigidMotion::squared_about_stated`, deciding nothing again. The production callers of the plain `RigidMotion::squared_about` were moved to `squared_about_stated` as well, since the plain one drops the stated read. `RigidMotion::squared` and `RigidMotion::squared_about` are in `disallowed-methods`. Two production doors are left: the decided mints, and the held-stated one. The viewer's `rigid_of` holds its rigid map's image of `z` the same way.

The held door is `Circle::new(frame, radius)` on a frame the caller
holds, moves or decides.

## Closed

Both halves are done (`## The narrowing`). No production code mints a frame raw. The one raw mint left in a library is the test-support `geom_brep::newell_plane`, under its own row (`work/onehome/newell-plane-squares-its-normal-and-reference-undecided.md`). The frame mints' remaining library uses (the door bodies and the test-support fixtures) are pinned per file in `scripts/gates/frame-mint-doors.counts`, so a new one is red even under an `#[expect]` written for something else.
