---
id: a-touch-on-a-span-with-no-least-speed-costs-its-crossings
kind: issue
title: geom-brep: on a span whose net bounds no least speed, one touch refuses the whole span, the crossings found on it included
status: open
opened: 2026-12-24
priority: P3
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

P3: the refusal is sound, and no body of ours reaches it (counted below).
An edge on a clamped spline is certified only
where its bound is decided positive (`certify.rs`,
`CertifyRead::NurbsSpanMeter`), so an ordinary cut of an ordinary loft
does not reach it by a body's own clamped edge. An edge on a closed cubic
can, since its loop is what certifies and its clamped view is what is
read. The one body driven that way (a cylinder's rim as a closed cubic
with a slow stretch) does not finish for another reason: tier 3 meters
the same view (`a-window-on-a-span-with-no-least-speed-is-dropped`). No
boolean of a loft was driven for this row.

### Counted on `sweep`'s bodies (2026-12-26)

**No body reaches it.** A line logged wherever a span's bound is not positive
(`widened`, `owed_ends`), over `sweep`'s suite at 1e-9 on main at ab208ab0742:

| tests | run | events |
|---|---|---|
| the fast set | 3249, all run to the end | 0 |
| slow ones named loft, spline, elbow, revol, swept or tube, but for the bricks through a cut loft | 931, of which 70 were stopped at 90 s | 0 |

The same line logs hundreds on `geom-brep`'s rows of nets with no bound. Not
counted: `topo`'s own tests, STEP import, and what a stopped test does after
90 s.

**What would raise it**: an imported spline (STEP) whose first two control
points coincide, which has no speed at that end, or a body of ours that logs
a line.

## Fix

**A window is widened at each of its two edges, by the speed there.** With `v`
the speed at the edge and `A` a bound on `|C″|` over the `W = 2·Kε/v` of
parameter outward of it, the speed stays past `v/2` over `W` where
`A·W < v/2`, so `W` is at least `Kε` long and is the reach on that side. The
pair walk proves its arcs this way (`curve_pair/walk.rs`, `Read::near`). Where
it does not show, the window runs to the span's end on that side alone. In
the pose above both sides of the touch at 0.3 show it, the speed there being
0.67, and 0.8 is reported.

A gap from a window or an end is metered by the span's least speed too
(`on_span`, `owed_ends`, the graze's reach in `pose.rs`), and needs the same
local speed: a gap of `W` or more is past the escalation, and a shorter one is
metered at `v/2`.

The bound over a knot span (`carrier_speed::speed_inf_between`) does not do:
the pose is one knot span.

A closed cubic with no floor meets another refusal first
(`a-closed-cubic-with-no-floor-is-refused-as-running-backwards`).
