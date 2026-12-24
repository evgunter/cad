---
id: a-touch-on-a-span-with-no-least-speed-costs-its-crossings
kind: issue
title: geom-brep: on a span whose net bounds no least speed, one touch refuses the whole span, the crossings found on it included
status: open
opened: 2026-12-24
priority: P1
cost: M
---

What PR 10377 costs. A window over what a walk could not settle is
widened by the band's escalation, a length, taken to the parameter at the
span's least speed. Where the net bounds none, the window is the whole
span (`curve_face.rs`, `widened`), so one touch refuses the span and
nothing found on it is reported. That is sound, and wider than it needs
to be.

## The pose

The cubic with `z = (t − 0.3)²(t − 0.8)`, `x = t² − 1.2666t` and
`y = s·t` over `[0, 1]`, against `z = 0` at a zero of 1e-9: it touches
the plane at 0.3 and crosses it at 0.8. The smaller `s`, the slower it
is near 0.63.

| `s` | least speed bounded | sampled | before 10377 (`59c97ec4fa`) | now |
|---|---|---|---|---|
| 0.03 | 0.017 | 0.030 | refused at `[0.29985, 0.30015]`; 0.8 found | the same |
| 0.01 | -0.011 | 0.010 | **`Ok`, 0.8 alone: the touch is dropped** | refused over `[0, 1]`; nothing found |
| 0.001 | -0.018 | 0.001 | **the same** | the same |

The touch and the crossing lie where the carrier is not slow, so a least
speed over the stretch round each would meter both.

## What reaches it

P1 and not P0, as read. An edge on a clamped spline is certified only
where its bound is decided positive (`certify.rs`,
`CertifyRead::NurbsSpanMeter`), so an ordinary cut of an ordinary loft
does not reach it by a body's own clamped edge. An edge on a closed cubic
can, since its loop is what certifies and its clamped view is what is
read. The one body driven that way (a cylinder's rim as a closed cubic
with a slow stretch) does not finish for another reason: tier 3 meters
the same view (`a-window-on-a-span-with-no-least-speed-is-dropped`). No
boolean of a loft was driven for this row.

## Beside it

A closed cubic whose loop bound is decided below zero does not certify,
and the reason given is false: `IntervalNotForward` with a negative
margin, as if its edge ran backwards. The loop interpolated through
`(-0.45, 0.4)`, `(0.9, -0.6)`, `(-0.65, -0.25)`, `(-0.5, -0.9)` and
`(1, 0.15)` has a bound of -0.14 and a sampled least speed of 0.18; its
arc over `[0.1, 3]` is refused so. This is older than 10377.

## Fix

A least speed per stretch of the carrier, read in `geom` beside
`accel_upper_bound_over`, and a window widened stretch by stretch: each
crossed at its own speed, and one with no least speed taken whole. The
census wants the same reader
(`work/cpair/the-census-spline-speed-floor-refuses-whole-arcs.md`).
