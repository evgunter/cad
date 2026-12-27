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

**A cure to weigh.** Over a box, where the foot does not decide and the cells' middles stand on the wall, the walk answers "not shown"
at once. What it loses is the misses that only the walk shows, and those are to be counted first.

**Done** when a refused edge over a box answers in a bounded memory.
