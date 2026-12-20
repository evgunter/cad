---
id: an-incidence-reads-last-sample-is-its-spans-end-only-up-to-a-rounding
kind: issue
title: An incidence read's last sample is t0 + (t1 - t0), which misses t1 by an ulp on about one span in sixteen
status: open
opened: 2026-12-19
priority: P3
cost: E
---


## The finding

Found by the replay switch's implementer (PR 9610), tracing a claim the
BOXFINISH probe read and did not trace ("the on-surface sampling of an edge's
re-certification reaches the exact end parameter at every arm"; the
switch's row,
`work/boxfinish/a-replay-finish-admits-a-body-the-builds-own-finish-refuses.md`).

- The certify schedule does reach it: `geom_brep::certify::schedule_param`
  returns `t0`, the midpoint and `t1` themselves at fractions 0, ½ and 1.
- The incidence read's does not: `geom_brep::pcurve_cache`
  `sample_schedule` maps every index through `Real::station`
  (`geom_core::constant::station`, `t0 + (t1 - t0) * (i / n)`), so its
  last sample is `t0 + (t1 - t0)`, which in `f64` is not `t1` on 6,035
  of 100,000 uniform spans in [−10, 10] (measured in Python with the
  same expression). The read behind `incidence_over_span_as` (an edge's
  incidence on its face's chart, D3) then samples the carrier an ulp
  off the span's end on those spans, and at the box scalars the station
  is an enclosure of that expression rather than the end.

Not shown to change a verdict: the miss is one rounding of the
parameter, far inside any band. It is the class `schedule_param`
already closes for its own schedule.

## Asks

Read the ends as the ends in `sample_schedule` (as `schedule_param`
does), or make `Real::station` return `t1` at `i == n`; and say which
other callers of `station` sample a span's end.
