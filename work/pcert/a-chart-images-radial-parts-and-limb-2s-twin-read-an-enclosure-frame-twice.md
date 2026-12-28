---
id: a-chart-images-radial-parts-and-limb-2s-twin-read-an-enclosure-frame-twice
kind: issue
title: At an enclosure scalar the closed-form chart arms take radial parts in space before reading an azimuth, and limb 2's twin squares the frame again
status: open
opened: 2026-12-23
priority: P2
cost: E
---


The cone section's arm of `derive_class_zero` and check 4's twin
(`orthonormal_chart`) each read an enclosure frame once (PR 10002). Two
readings of the same shape were left:

- **Radial parts taken in space.** The cylinder, sphere and torus arms of
  `derive_class_zero` (`crates/geom-brep/src/pcurve_cache.rs`), and the
  cone's line and rim arms, form `v − axis·(v·axis)` and then dot it with
  the chart's own two axes. On a square frame the second step alone gives
  the same number, and at `Interval` the first enters the axis twice more.
  On the cone's section it cost 0.60 of the band's zero against 0.53.
- **Limb 2's twin squares again.** `limb2_twin` (same file) reads
  `stated.square().axis`, which at `Witness::Exact` squares an axis the
  frame already encloses. The seam it takes off the axis alone is a
  separate matter and should stay.

No row is known to stop on either. A candidate is the pocket of
`the-mirror-of-a-filleted-pocket-off-the-grid-escalates-its-rows-envelopes-at-1e-12`,
whose refused rows are images on cylinders and tori.

## Fix

Read each once, as the cone section's arm does, and measure the pocket's
rows before and after. At `f64` the spelling moves roundings, so read the
1e-12 rows of `geom-brep` and `sweep` both ways.
