---
id: a-trims-zero-trig-channel-is-read-off-a-point-enclosure-so-a-box-refuses-a-trim-f64-reads
kind: issue
title: chart_region::pcurve_entry admits a harmonic image as straight only where its trig coefficients are the point zero, so a box can refuse a trim f64 reads
status: open
opened: 2026-12-22
priority: P2
cost: M
---

Found by the chart-region-tilt unit's sweep (PR 9751). Read from the code,
not measured on a document.

Two sites in `crates/topo/src/chart_region.rs` read a coefficient of a
harmonic image as zero only where it is the point `0` (`exact_zero`), so a
coefficient that is the double zero at `f64` and an enclosure about zero
over a box is read two ways:

- `pcurve_entry` admits the image as a straight chart segment only where
  its free channel's `cos` and `sin` coefficients are zero. The box refuses
  `NonPlanarTrim`. This one is one-sided: the box does not answer
  otherwise.
- `held_axis` reads a winding image (a cylinder's rim) as a row only where
  its free channel's linear term is zero. Over the box it says `None`, so
  the wall is no rectangle of its chart and the pair takes the general
  walk, where `f64` takes the band's reading. This one is not one-sided:
  the two lanes ask different questions of the pair.

**What done is.** The straightness of an image, and the coordinate it
holds, read from its kind, or decided, at every scalar; and a row for each
site that reads such a trim alike at `f64` and over a box.
