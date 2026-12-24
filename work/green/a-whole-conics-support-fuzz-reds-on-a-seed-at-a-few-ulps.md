---
id: a-whole-conics-support-fuzz-reds-on-a-seed-at-a-few-ulps
kind: issue
title: The whole-conic support fuzz reds on some seeds, a few ulps past its slack
status: closed
opened: 2026-12-23
priority: P2
cost: E
closed: 2026-12-23
---

`geom` `cover::tests::whole_span_rows::a_whole_conics_support_holds_every_member`
varies its seed, and fails on main at `05d1cfe40` with

    CAD_FUZZ_SEED=0xc239b0c03023caeb CAD_FUZZ_EFFORT=1

> #189 tilt 1.7624821991639665e0: f64 reads 1.8372746519379373, the member
> [1.8372746519379348, 1.8372746519379384]

The `f64` reading lies inside the member's enclosure. The assertion asks
more: that it stand within `4ε·scale` of the enclosure's far end on each
side, and here it stands 11 ulps from the low end, past that slack. So the row's slack
is what fails, and no bound. It is in the fast set, so it can red any PR's
gate. Found by PR 10069's lane at ε = 1e-12; the seed fails at 1e-9 too.

## Closed

Closed with BOXFINISH's
`a-whole-conics-support-row-fails-on-a-seed-where-f64-reads-a-few-ulps-under-the-enclosure`,
the same finding, which says what the row asks now.
