---
id: an-edge-refused-on-its-spline-wall-is-then-walked-for-gigabytes-over-a-box
kind: issue
title: An edge refused on its spline wall over a box is then read against the wall for gigabytes, to choose the refusal's kind
status: closed
opened: 2026-12-26
priority: P2
cost: M
branch: boxfinish/a-search-over-a-box-holds-no-more-than-it-reads
closed: 2026-12-27
pr: 11766
---


**What happens.** Where the certificate of an edge's image on a spline wall refuses, the edge is read against the wall
(`pcurve_cache::incidence_ended`, `certify::spline_lane_refusal`). Over a box that read walks the wall's cells for each sample that its
foot does not decide, up to 4,096 visits of 65 samples, each writing its arithmetic as new expressions. On a loft's wall one refusal
runs out of 4 GB in about 20 s.

**The read is not only words.** It chooses the refusal's kind: read off the wall it is an `Off`, which `topo` ends as a fault, and
undecided it is a margin, which `topo` may split (`ChartRegionError::refusal`, `validate.rs`'s residual and escalated findings).

**What brought it to light** is cured (`a-loft-cut-level-over-a-box-runs-out-of-memory`): those edges certify. Any other image that a
spline wall's certificate refuses over a box still reaches the walk.

**Who reads the kind**, so that it need not be looked up again:

- `geom-brep`'s `certify.rs`, `Judged` and `Shows`: a wall that the edge is shown off outranks the lane's own refusal;
- `topo`'s `chart_region.rs`, `refusal`: `Off` ends as `Aborts`, `Undecided` as `Refusal::Margin`;
- `topo`'s `validate.rs`, `vertex_on_plane` and `edge_on_plane`: a residual finding against an escalated one.

## Closed (PR 11766)

Where a sample's foot is undecided and the brackets' middles put it on the sample, the walk is not taken: no enclosure in it can show
the sample off, since the floor of the cell that holds the foot encloses the floor of the middles, which is at most their distance at the
foot (`spline_incidence`'s module docs). The sample is left unsettled by one reading. The refusal stays the kind it was.

**Counted on drawn walls and samples, with the walk against without it:** 1,712 reads at `f64`, 1,712 at `Interval` and 77 at
`Sym<Interval>`, none differs. Of the 77, the 16 that the rule meets took up to 16 s and take at most 5 ms; no other took over 0.13 s.

**On the lofts**, with the certificate as it was before PR 11731: refused in 0.4 to 0.7 s under 110 MB, at ±1e-3 and ±1e-5, where they
ran out of 4 GB.

**What still walks:** a sample whose middle stands off the wall by less than the box's own width. Those drawn are cheap.
