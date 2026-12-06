---
id: carrier-frames-the-production-mints
kind: unit
title: Carrier frames (ii): every production construction site mints its carrier's frame at the lane scalar, per crate
status: closed
opened: 2026-11-17
closed: 2026-12-02
priority: P1
cost: H
parent: carriers-hold-their-frame-as-unitvec3-and-rigidmotion-and-check-1s-frame-half-goes
---


Rides on `carrier-frames-the-types-and-the-lift`. Every production
construction site mints its carrier's frame at its lane scalar, with a
typed refusal plumbed through where the mint can refuse. The sites are
`step-import` (file data goes through a decided mint), `sweep`, the
`topo` operations and offsets, and `geom-brep`. It is to be fanned
out one lane per crate group.

Opened (2026-11-23): its trigger fired when PR 7131 merged and
`carrier-frames-the-types-and-the-lift` closed. Nothing else gates it.

## Done

Every production construction site mints its carrier's frame decided at its lane scalar, with a typed refusal where the mint can refuse, or keeps the frame it holds. The raw mints are banned in production (`clippy.toml`), so a new one does not compile outside tests. By ONEHOME, in:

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
