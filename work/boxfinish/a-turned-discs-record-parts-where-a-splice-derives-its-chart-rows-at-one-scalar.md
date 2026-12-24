---
id: a-turned-discs-record-parts-where-a-splice-derives-its-chart-rows-at-one-scalar
kind: issue
title: Two discs of one radius, one turned, build over ±1e-6 with nothing open and a record that parts: chart rows are derived at a splice at f64 and later over the box
status: closed
opened: 2026-12-24
priority: P1
closed: 2026-12-24
---


The union of
`a-disc-turned-on-another-of-its-radius-is-refused-or-left-open-over-any-turn`,
the second disc's seams 0.7 rad from the first's, turned by ±1e-6 at
`Sym<Interval>`, ε 1e-9. It builds, leaves nothing open, and holds 20416
decisions where the `f64` build holds 20383. ERROR-DESIGN E6 calls that a kernel
defect, `Parted`. A second rim in quarters at 0.3 rad does the same, 31345
against 31276, once the rule of
`work/conic/a-circles-closed-foot-leaves-a-second-order-remainder-in-its-gap-over-a-box`
lets it build.

**Where they part, measured.** Entry 18960: the `f64` build reads
`ChartIncidence::Cylinder` there and the box goes on to `WedgeRead::Arm`. By
caller, the reads of that name differ in two places outside certification:

| who derives a chart row | `f64` | box |
|---|---|---|
| `pcurves/site.rs` `site_rows`, from a splice in `euler.rs` | 34 | 32 |
| `pcurves/complete.rs` `fill_face` | 0 | 4 |

## Closed as a second sight of `work/topo/a-re-chart-keeps-a-restated-edges-rows-by-same-value-so-the-symbolic-scalar-drops-them`

This row first blamed `site_rows`, which answers a refused walk by clearing the
face's rows. **Run, that is not what happens**: it clears nothing, at either
scalar. What differs is an earlier door. The merge leaves the two walls on one
record, and the re-chart (`attach.rs` `set_face_surfaces_certifying`) drops the
rows of 14 half-edges over the box and of 10 at `f64`: it keeps a restated edge's rows
where `Real::same_value` finds its curve unmoved, and `Sym` answers that `false`
always. `describe_edges` then finds gaps on two walls and mints nothing there,
and the finish fills them. The width of the box has no part in it.
