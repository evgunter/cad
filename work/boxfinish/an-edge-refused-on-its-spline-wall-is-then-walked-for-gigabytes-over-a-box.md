---
id: an-edge-refused-on-its-spline-wall-is-then-walked-for-gigabytes-over-a-box
kind: issue
title: An edge refused on its spline wall over a box is then read against the wall for gigabytes, to choose the refusal's kind
status: open
opened: 2026-12-26
priority: P2
cost: M
---


**What happens.** Where the certificate of an edge's image on a spline wall refuses, the edge is read against the wall
(`pcurve_cache::incidence_ended`, `certify::spline_lane_refusal`). Over a box that read walks the wall's cells for each sample that its
foot does not decide, up to 4,096 visits of 65 samples, each writing its arithmetic as new expressions. On a loft's wall one refusal
runs out of 4 GB in about 20 s.

**The read is not only words.** It chooses the refusal's kind: read off the wall it is an `Off`, which `topo` ends as a fault, and
undecided it is a margin, which `topo` may split (`ChartRegionError::refusal`, `validate.rs`'s residual and escalated findings).

**What brought it to light** is cured (`a-loft-cut-level-over-a-box-runs-out-of-memory`): those edges certify. Any other image that a
spline wall's certificate refuses over a box still reaches the walk.

## Cured

Where a sample's foot is undecided and the brackets' middles put it on the sample, the walk is not taken: no enclosure in it can show
the sample off (`spline_incidence`'s module docs). The sample is left unsettled by one reading. The refusal stays the kind it was.

**Counted on drawn walls and samples, with the walk against without it:** 1,712 reads at `f64`, 1,712 at `Interval` and 77 at
`Sym<Interval>`, none differs. Of the 77, the 16 that the rule meets took 10 to 16 s at most and take 5 ms; no other took over 0.13 s.

**On the lofts**, with the certificate as it was before PR 11731: refused in 0.4 to 0.7 s under 110 MB, at ±1e-3 and ±1e-5, where they
ran out of 4 GB.

**What still walks:** a sample whose middle stands off the wall by less than the box's own width. Those drawn are cheap.
