---
id: carriers-hold-their-frame-as-unitvec3-and-rigidmotion-and-check-1s-frame-half-goes
kind: issue
title: Carriers hold their directions and frame as UnitVec3 / RigidMotion, and check 1's frame half goes
status: closed
opened: 2026-11-16
closed: 2026-12-02
priority: P1
cost: H
refs: [7006, check-1-reads-a-turning-frames-length-off-its-bracket]
---


Decision 1 of fork 274 (PR 7006, merged), built against `docs/DESIGN.md`
[scalars] as now worded. What a lane scalar takes from `f64` is a choice,
never a claim. A frame is a claim: it asserts that it is a rotation, so it
"is built at the lane scalar, from its own inputs and those choices, and is
held as the claim it is (a frame as a `RigidMotion` or `UnitVec3`, never as
its entries), so no gate reads it back from entries that, at a box scalar,
no longer carry it". [placement.frame] puts the same frame in a function
of the operation's inputs.

## What changes

- **Carriers hold their frames as claims.** The directions and frames of
  the `geom` carriers become `UnitVec3` / `RigidMotion`, not raw `Vec3`
  entries: the `axis`/`u_ref` frame of a cylinder, sphere, torus,
  circle, ellipse or spiric, and the directions of a line and a plane.
  Every construction site mints them at the lane scalar.
- **Check 1's frame half goes.** Tier-3 check 1 stops reading the frame
  back from its entries:
  - `geom::convention::frame_margins` (`crates/geom/src/convention.rs:163`)
    and the `representability_margins` frame terms built on it;
  - `frame_defect` (`crates/geom-brep/src/pcurve_cache.rs:6504`), its
    `EnvelopeTerm::Frame` charge (`pcurve_cache.rs:6408`), and the
    projected lane's check (`pcurve_cache/projected.rs:2735`);
  - `implicit.rs`'s `unit_defect` reads of `u_ref` and `axis`
    (`crates/geom-brep/src/implicit.rs:2017`).
- **The code docs change with it:**
  - `geom`'s at-rest paragraph (`crates/geom/src/lib.rs:71`, "At rest,
    `topo`'s tier-3 check 1 certifies…");
  - the "What is NOT this type" paragraphs of `UnitVec3`
    (`crates/geom-core/src/linalg/unit_vec.rs:62`) and `RigidMotion`
    (`crates/geom-core/src/linalg/rigid_motion.rs:200`);
  - the `bounds_allowlist` entry that admits the frame read
    (`crates/geom-core/src/real.rs:1369`, checked by
    `scripts/gates/bounds-allowlist.sh`).

## Open point to settle in the build

**The f64 → box lift.** A carrier minted at `f64` and read at a box
scalar needs its `UnitVec3` / `RigidMotion` lifted so that it is still
the claim, not entries re-read. The build settles how the lift carries
the claim (re-minted at the lane scalar from the construction's inputs,
or carried as a certified rotation) and states it at the types.

## Closes with it

`check-1-reads-a-turning-frames-length-off-its-bracket`. There a frame
that truly turns over the box reads non-unit at first order in the box,
because check 1 reads its length off its bracket. With no frame half
left there is nothing to read.

## Done when

Every carrier's directions and frame are `UnitVec3` / `RigidMotion`, and
check 1 has no frame half. The sites above are gone or re-worded, and
check 1 decides on the turning-frame row's case at every width (its
2026-11-21 table). That case still does not build or finish: what stands
behind check 1 is
`a-sweep-on-a-boxed-turned-sketch-plane-refuses-its-ends-at-first-order-in-the-box`
and
`a-body-moved-by-a-boxed-turn-refuses-its-edges-and-pcurves-at-first-order-in-the-box`.

## Check 1's frame half: gone (2026-11-21)

By ONEHOME, on `onehome/check1-frame-half`. After PR 7131 every carrier
that `geom::convention::frame_margins` read holds a `Frame` (cylinder,
sphere, torus, spindle, circle, ellipse, spiric); lines and planes had
no check-1 margin. So:

- `frame_margins` and the `representability_margins` frame terms are
  deleted, with `ConventionMeasure::{Length, Tilt}` and `topo`'s
  renderings of them; `representability_margins` takes no band.
- **The open point, settled at the types.** A frame's distance from the
  rotation it holds is `geom::Frame::rounding`. At an enclosure scalar it
  is zero, by the argument in its doc: every mint there encloses an exact
  rotation (the polar read of an `f64` frame; a formula that yields a
  rotation in exact arithmetic; a product, transpose or signed
  permutation of such), and no production door mints one from raw
  entries. At a point scalar the defect is measured from the entries
  with their running bounds, exact apart from rounding, so composition's
  drift is followed with no constant to prove.
- `pcurve_cache`'s `frame_defect` (check 4's `EnvelopeTerm::Frame`, its
  projected and focal arms) reads `Frame::rounding`; `implicit`'s
  circle–sphere `frame_error` is zero at an enclosure scalar and
  measured at a point scalar.

What remains of this row is the directions of a line and a plane, the
frames lane's `UnitVec3` half.

## Done

Every carrier holds its directions and frame as `UnitVec3` / `RigidMotion`, and check 1 has no frame half. Every child row is closed:

- `carrier-frames-the-types-and-the-lift`
- `carrier-frames-a-lines-dir-is-a-unitvec3`
- `carrier-frames-check-1s-frame-half-goes`
- `carrier-frames-the-production-mints`
- `carrier-frames-the-turned-disc-reading`
- `blend-arms-perp-unit-is-an-undecided-gram-schmidt`
- `perp-unit-takes-an-unchecked-unit-axis`
- `a-ring-path-through-a-point-on-its-axis-is-set-aside-as-a-frame-cause`

`check-1-reads-a-turning-frames-length-off-its-bracket`, which closes with this row, is closed. The PRs:

- 7131: carrier frames (i). The carrier variants hold their frames as `RigidMotion`, and a stored frame is read at `Interval` as its polar factor.
- 7323: check 1's frame half goes. A carrier's frame is rigid by type, and its `f64` rounding is measured where it is levered.
- 7349: carrier frames (v). A line's `dir` is a `UnitVec3`.
- 7610, 7625, 7631: the per-crate production mints. step-import mints its recognized and snapped frames decided (G2). sweep's carrier frames are minted decided with typed refusals (G1). geom, geom-brep, topo and editor-core mint their frames decided or keep the frame they hold (G3).
- 7663: topo's remaining production `Frame::new` mints, 15 of 17, and a reflected frame through geom-core.
- 7935, 7959, 7986: the `Curve3::circle` sites in geom, step-import, topo, sweep and geom-brep, built on held or decided frames.
- 8006: `ring_path`'s parallel and crest meet minted decided. A degenerate path is a typed cause.
- 8007: `Frame::new`, `Curve3::circle` and `Ellipse::anchored` disallowed in production (the narrowing, first half).
- 8010: the decided mints state the frame door's frame. `RigidMotion::squared` and `squared_about` are banned in production, which leaves two production doors: the decided mints and `squared_about_stated`. The frame mints' library uses are pinned per file (`scripts/gates/frame-mint-doors.counts`).
- Pin and main-red fixes along the way: 7952 (the seamless pipes' `FRAME_COST` pin retires), and 8005 (three `torus_ring_rows` re-pinned to the crest-angle decision).

The turning-frame case still does not build. What stands behind it is not this row's, and has its own open rows: `a-sweep-on-a-boxed-turned-sketch-plane-refuses-its-ends-at-first-order-in-the-box` and `a-body-moved-by-a-boxed-turn-refuses-its-edges-and-pcurves-at-first-order-in-the-box`.

Open follow-ups, all P2, each its own row in `work/onehome/`:

- `newell-plane-squares-its-normal-and-reference-undecided`: the one raw mint left in a library, in test-support.
- `sweep-corner-chart-hand-spells-a-levered-decided-mint`: geom-core has no levered decided mint.
- `a-frame-squared-from-a-near-axis-seam-is-square-only-to-eps-over-sine`
- `two-meridian-helpers-state-a-spheres-meridian-on-different-seams`
- `ring-path-reads-nine-directions-by-an-undecided-normalize`
- `a-rim-spells-its-circle-twice-in-loose-fields-and-its-frame`
- `analytic-carriers-read-through-point-value-and-the-enclosure`
- `an-enclosure-frame-holds-a-rotation-by-its-mints-and-no-type-states-it`
- `squareframe-holds-its-axes-as-unitvec3`
