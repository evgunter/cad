---
id: a-turned-discs-record-parts-where-a-splice-derives-its-chart-rows-at-one-scalar
kind: issue
title: Two discs of one radius, one turned, build over ±1e-6 with nothing open and a record that parts: chart rows are derived at a splice at f64 and later over the box
status: open
opened: 2026-12-24
priority: P1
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

**The reader, by reading, and not confirmed by a run.** `site_rows` walks the
loops that the splice leaves, and answers a refused walk by clearing the face's
rows: `let Ok(pinned) = walk_cycle(…) else { return Ok(SiteRows::Clear(…)) }`.
The refusal is dropped there, and `fill_face` derives the rows later. So where the
walk refuses at one scalar alone, the two records part with nothing on the log.
Which refusal it is was not read. The box holds one `PcurveJointRead::Branch`
more, so a branch between two images is the first to look at.

**Done** when the two records are equal, or the refusal that `site_rows` drops is
on the log.
