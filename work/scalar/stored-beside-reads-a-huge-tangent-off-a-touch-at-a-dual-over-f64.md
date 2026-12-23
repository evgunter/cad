---
id: stored-beside-reads-a-huge-tangent-off-a-touch-at-a-dual-over-f64
kind: issue
title: curve_face::stored_beside gives a huge tangent instead of a refusal where two curves touch at a dual over f64, since its slope is rounding and not zero
status: dispatched
opened: 2026-12-23
priority: P1
cost: M
branch: scalar/a-stored-meeting-keeps-its-tangent
---

Found by `a-spline-faces-boundary-meeting-is-split-with-a-zero-tangent-at-a-dual-over-interval`, checking what the door answers where the two curves are parallel.

**What is wrong.** `curve_face::stored_beside` (`crates/geom-brep/src/curve_face/store.rs`) divides by a slope of `|da × db|²`, and `StoresCrossing::lifted` refuses only where that slope's sign is not decided. Over an enclosure a touch's slope straddles zero, and the door refuses. Over `f64` the slope is the square of a rounding error, almost never exactly zero, so its sign is decided, and the tangent is a rounding error over that: a wrong derivative with no refusal.

**Measured** 2026-12-23 by a probe that was not kept: the unit circles about the origin and about `(2, 0, 0)`, the second sliding along `x`. They touch at `(1, 0, 0)`, and the tangent of both parameters is 0 by symmetry.

| | `meet` gives | `stored_beside` gives |
|---|---|---|
| `Dual<f64>`, first circle | 0 | refuses, `FlatSlope(None)` |
| `Dual<f64>`, second circle | −2.4e-16 | **−2.04e15** |
| `Dual<Interval>`, both | 0 to 2.4e-15 | refuses, `FlatSlope(Some(_))` |

**Who is reached.** The trim side of a crossing (`carrier_cross::stored_at`, called by `face_reading::on_the_trim`) and an edge that touches a spline face's boundary (`reduce::spline_face`). Only a line or a conic against a line or a conic is reached: where either curve is a spline the walk refuses a touch before the door (two poses measured, `curve_pair_meet_stretch` in band). `reduce::spline_face` read the closed form's own tangent at `Dual<f64>` before it took this door, so for that pose the door made it worse.

**What would fix it.** The door has to decide that the two curves are parallel, and not that a number is zero. The sine between them against the run's band, levered at a length, is one way. Which length is the open question: `lifted` says of its slope that it is "no length the run's band could be held against". It must be decided at the dual alone, so that no answer at `f64` moves.

## Leaving the meeting's own tangent alone at `Dual<f64>` does not fix it (2026-12-23)

The idea: at `Dual<f64>` the polish steps at `T` and keeps its tangent, so the door would be needed only where the polish went through `from_computed`. **False as stated: a walked meeting need not come from the polish.** `curve_pair`'s walk first offers its witness points (`witnesses` in `crates/geom-brep/src/curve_pair/walk.rs`: each span's middle, and points halfway to the feet of the other's ends). One that lies on the other curve is the meeting, at its own parameter, which is a constant, and the polished pair is then ringed out.

Measured through `geom_brep::curve_pair::meet` at `Dual<f64>`, ε 1e-9, by a probe that was not kept. Each first curve slides along `x` at unit rate.

| Pair | Model's tangents | `meet` gives | `stored_beside` gives |
|---|---|---|---|
| `(0.4t − 0.37, 0.98 + 0.4t²)` over `(0, 1)` × `(3s² − 2s, 12s(1 − s))`, at `t = 1/2` | −2.1818, −0.0909 | **0, −0.0149** | the model's |
| the same meeting, the first curve over `(0, 0.9)` | −2.1818, −0.0909 | the model's | the model's |
| the quadratic on `(−0.15, 0) (0, 0.01) (0.15, 0.03)` × the line `x = 0`, at `t = 1/2` | −3.3333, −0.1 | **0, 0** | the model's |

So the door is needed at `Dual<f64>` too, for walked pairs. What is left of the idea: only pairs read in closed form reach the door at a touch, and all of those measured keep the right tangent at `Dual<f64>`. A meeting that said whether its parameters came from a polish taken wholly at `T` would let the door leave exactly those alone. That fact would have to come out of `meet` with the meeting.
