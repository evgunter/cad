---
id: two-coaxial-cones-of-one-slope-half-a-tolerance-apart-refuse-the-extent-scan
kind: issue
title: Two solids that touch along a circle, of one slope on its two sides, refuse where the circles' radii part by half a tolerance
status: open
opened: 2026-12-28
priority: P3
cost: M
---

**Found** reading how a disc and the plate about it stand to each other, once a line parallel to a cone's generator had
its root. `f64`, default ε, both orders.

**The document.** A frustum about `y`, radius 0.9 at `y = 0` to `1 + d` at `y = 1`, met with a round plate over
`y` in [0, 1] out to radius 3, its bore 1.1 wide at `y = 0` and 1 at `y = 1`.

| d | One slope (0.9 and 1.1) | Two slopes (0.9 and 1.13, 1.0 or 1.3) |
|---|---|---|
| 0, -0.01 ε, -0.2 ε | nothing in common | nothing in common |
| ±0.5 ε, -0.9 ε | `FallbackExtentUnsupported` | nothing in common |
| ±3 ε, ±30 ε | escalates | escalates |
| 300 ε, 3000 ε | a body | a body |

The refusal names the two cones' carriers as near-tangent with no event seen on the crossing layer. The two radii are
one within the tolerance there, so "nothing in common" is the answer that the other slopes give.

**Done when** the pair of one slope answers as the others do inside the band.
