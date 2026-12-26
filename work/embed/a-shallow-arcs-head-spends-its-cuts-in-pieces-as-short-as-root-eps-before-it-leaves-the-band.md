---
id: a-shallow-arcs-head-spends-its-cuts-in-pieces-as-short-as-root-eps-before-it-leaves-the-band
kind: issue
title: A shallow arc's head is followed in pieces about as short as the root of ε, so it spends its 4,096 cuts inside the band and a valid cusp refuses HeadCuts
status: open
opened: 2026-12-24
priority: P2
cost: M
---

## Finding

A cusp of two arcs on near-concentric carriers, extruded to height 1
(`sweep::all a_tangent_joint_on_near_concentric_carriers`,
`joint_loop(d, −0.5ε, 0, 2, −1.6)`): the unit circle about the origin, and a
circle about `(d, 0)` of radius `1 − d − 0.5ε` that runs back 1.6 rad the way
the first came. Both walls share the ruling at `(1, 0)`. Main `416f49cff6`,
`f64`, the whole body asked at 65,536 pairs:

| d | ε | verdict | the arc leaves the band at | the head reached |
|---|---|---|---|---|
| 40ε | 1e-9 | `Budget { HeadCuts }` | 0.741 | 0.3670 |
| 100ε | 1e-9 | `Budget { HeadCuts }` | 0.462 | 0.3678 |
| 200ε | 1e-9 | `Budget { HeadCuts }` | 0.325 | 0.2956 |
| 400ε | 1e-9 | embedded, 1.9 s | 0.230 | |
| 40ε | 1.37e-12 | `Budget { HeadCuts }` | 0.741 | 0.0115 |
| 100ε | 1.37e-12 | `Budget { HeadCuts }` | 0.462 | 0.0144 |
| 40ε to 400ε | 1e-6 | embedded | | |

The refusal is between the top cap `1v1` and the first arc's wall `3v1`, on
edge `8v1`, the second arc's edge of the cap, from the cusp's vertex.

**The body is valid.** The second arc stands `d·(1 − cos θ) + 0.5ε` inside the
first at an angle `θ` past the cusp, to first order in `d`. That is 11ε, the
band, at `cos θ = 1 − 10.5ε/d`, and only grows from there to the arc's end at
1.6 rad: 41ε there at `d = 40ε`. The arc leaves the band once and stays out.

**What a cut achieves.** Not a fixed fraction, and the cuts are not spent
beside the vertex: a cut advances by about one length. At ε 1e-9 the 4,096
reach 0.367 at `d = 40ε` and at `d = 100ε` alike, 9e-5 a cut. At 1.37e-12
they reach 0.0115 to 0.0203, 3e-6 to 5e-6 a cut. The ratio is near
`√(1.37e-3) = 0.037`. So a piece is decided at the length where its curvature
over the piece is lost under the band, `√ε` in size, whatever the edge's
distance. An arc that stays in the band for a length `s` needs about
`s/√(8ε)` pieces: 8,000 here at `d = 40ε` and ε 1e-9.

## Fix

Read the arc against the arc of the face's boundary beside it in one piece.
Both are arcs of circles in one plane, so their distance along the piece has a
closed form, and its greatest value is at an end or at one stationary point. A
piece is then as long as the arc stays in the band.

Pinned by `a_cusps_walls_are_certified_and_its_arc_is_followed_as_far_as_the_cuts_go`,
which asserts the refusal at the default ε and below and is to be re-pinned
when this is built.
