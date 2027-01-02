---
id: names-that-say-offset-serve-every-fitted-surface
kind: issue
title: Names that say offset serve every fitted surface
status: open
priority: P2
cost: E
opened: 2026-12-24
---


These serve a blend's band as well as an offset, and are named for the
offset alone:

- in `crates/geom-brep`: `certify_offset_over`, `OffsetFitLane`,
  `OffsetFitLaneOf`, `OffsetFitError` (with its arm for a blend),
  `HeldOffsetCertificate`, `HeldOffset`, `OffsetClassification` and
  `OFFSET_FIT_DOOR_HOLDERS`;
- in `crates/topo`: `SurfaceSlot::offset()`, which answers a blend too.

`SurfaceSlot::offset()` misleads most, beside `FitCertificate::offset()`,
which answers `None` for a blend.

The rename is mechanical and changes no behaviour. It waits until the
branches of this program that use the names have landed
(`canal/band-fit`, `canal/band-contact`, `canal/carve`).
