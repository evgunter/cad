---
id: a-points-clearance-past-a-shared-end-is-walked-in-balls-as-short-as-the-gap-along-the-whole-box
kind: issue
title: A point's clearance from a span is walked in balls shorter than the gap along a stretch as wide as the box, so a line beside a wide arc asks 64,000 readings
status: open
opened: 2026-12-26
priority: P2
cost: M
---

**What is so.** `geom_brep::curve_pair::beside::point_clear` reads a point's distance from a span by balls about the middles of the
span's parts, each part shorter than the gap. Over a box every part along a stretch as wide as the box stands as near the point, so the
walk asks about the box's width over the gap, up to its budget of 4,096 pieces, and it is asked again at each cut that is tried.

**Measured** on the pair alone (main `e3c2872b30` with the walk's floor, `Sym<Interval>`, ε 1e-9): a line and an arc of radius 1,000 that
leave one point along one ray, the point moved by ±1e-3. The walk reads the two apart in 38 pieces and 64,323 parts each way, 2.3 GB for
the pair in both orders. At ±1e-5 it is 50 and 5,693. At `f64` the longest such walk over 4,457 drawn pairs was 123 parts.

A cap shared by the walks would lose the answer. Stopping where a part's own middle is not clear saves one part in a hundred.

**What may cure it**, not tried: the span's own distance from the point in closed form, for a line and a conic.

**Done** when that pair is read apart over ±1e-3 in a number of readings that does not grow with the box.
