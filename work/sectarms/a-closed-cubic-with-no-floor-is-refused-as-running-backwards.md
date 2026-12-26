---
id: a-closed-cubic-with-no-floor-is-refused-as-running-backwards
kind: issue
title: geom-brep: a closed cubic whose net bounds no least speed is refused as not forward, a false reason
status: open
opened: 2026-12-24
priority: P2
cost: E
---


Found while driving PR 10568. A closed cubic's edge is decided forward at
its loop's least speed (`certify.rs`, `decide_turn`;
`Extent::forward_by_arc`). Where the net bounds none and the bound is
decided below zero, the length reads negative, and the edge is refused
`IntervalNotForward` with a negative margin, as if its end came before
its start. The refusal is sound and its reason is false: a floor below
zero says nothing about the sense.

The loop interpolated through `(-0.45, 0.4)`, `(0.9, -0.6)`,
`(-0.65, -0.25)`, `(-0.5, -0.9)` and `(1, 0.15)` has a bound of -0.14 and
a sampled least speed of 0.18. Its arc over `[0.1, 3]` is refused with a
margin of -0.416.

A clamped spline has the honest reason at the same step
(`SpanMeterCollapsed`, `CertifyRead::NurbsSpanMeter`, decided before the
span). The fix is that gate for the closed cubic, or the chord, which
`forward_by_arc` reads only where the floor's reading is in the band.
