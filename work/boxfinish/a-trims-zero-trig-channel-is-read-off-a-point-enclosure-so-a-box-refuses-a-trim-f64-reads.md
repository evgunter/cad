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

`chart_region::pcurve_entry` (`crates/topo/src/chart_region.rs`) admits a
harmonic image as a straight chart segment only where its `cos` and `sin`
coefficients are the point `0` (`exact_zero`), and `held_axis` asks the
same of a rim's linear term. A coefficient that is the double zero at `f64`
and an enclosure about zero over a box refuses `NonPlanarTrim` there. It is
one-sided: the box refuses, it does not answer otherwise.

**What done is.** The straightness of an image read from its kind, or
decided, at every scalar; and a row that reads such a trim alike at `f64`
and over a box.
