---
id: a-full-wrap-wall-and-a-trims-zero-trig-channel-are-read-off-point-enclosures-so-a-box-takes-another-route
kind: issue
title: chart_region::wrap_band and pcurve_entry read structure off point enclosures, so a wall whose corners have width over a box takes the general walk f64 does not
status: open
opened: 2026-12-22
priority: P2
cost: M
---

Found by the chart-region-tilt unit's sweep (PR 9751). Read from the code,
not measured on a document.

- `chart_region::wrap_band` reads a wall as a full-period rectangle only
  where all four corners are point enclosures (`crates/topo/src/chart_region.rs`,
  "Exact-point reads"). A wall whose height moves over the box is no band
  there, so the pair goes to the fold and the region walk, where `f64`
  answers on `chart_region_cyl_band_area`. The two log different
  decisions, and the fold cannot serve two misaligned full-period walls.
- `chart_region::pcurve_entry` admits a harmonic image as straight only
  where its trig coefficients are the point `0` (`exact_zero`). A
  coefficient that is zero at `f64` and an enclosure of zero over a box
  refuses `NonPlanarTrim` there. That one is one-sided: a refusal, not
  another answer.

**What done is.** The wall's shape read from structure (its edges' image
kinds) or decided at every scalar, and a row that logs a full-wrap pair
alike at `f64` and over a box on its height.
