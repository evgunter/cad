---
id: a-cone-arc-past-the-span-weight-holds-a-break-an-edge-may-not
kind: issue
title: A cone cut near its axis refuses or measures loosely, since a hyperbola's one heavy rational span is uneven in its parameter
status: open
opened: 2026-12-23
priority: P2
cost: M
---

Found by `shell/open-conic` (2026-12-23). A plane × cone hyperbola arc is
one rational quadratic span up to the weight `2¹⁰`
(`crates/geom-brep/src/intersect/conic_arc.rs` `SPAN_WEIGHT_MAX`), which
is about the arc's length over its vertex's distance from the apex.

## Measured

The cone of radius 1 and height 1 against a brick whose side stands `d`
off the axis, `∩`, default ε (truth by a one-dimensional quadrature):

| `d` | answer |
|---|---|
| 5 cm | 0.473786852 ± 9e-7 (truth 0.473787193) |
| 1.5 cm | 0.50054 ± 0.0228 (truth 0.50861) |
| 1 cm, 6, 4, 3, 2 mm | `Escalated { section_site_foot_bend }` |
| 1, 0.7, 0.4 mm | `SectionUnwalked(Exhausted)` |

The arc is exact at every weight. What loosens is every reader that cuts
a span evenly in its parameter: a span of middle weight `w` is `w²` times
faster at its ends than in its middle, so the curvature bound over it
(greatest `‖C″‖` over least speed squared) overstates by about `w³`, and
the walk's and the area quadrature's cells are as uneven. Reading each
piece's `‖C″‖` against its own speed floor was tried: it clears the foot
reading and stops at the walk, at the same `d`.

Past the weight `2¹⁰` the arc is cut into spans joined at double knots.
An edge holding such a break is refused `CreasedCurve` at rest.

## Fix

Multiply each span of weight `w ≤ √2` by `σ(t) = 1 − 2(w − 1)·t(1 − t)`.
The points do not change, and the spans' homogeneous first derivatives
meet, since for spans equal in the hyperbola's parameter
`w·M₁ + w·M₂ = 2w·B` at a break `B` (homogeneous points): the jump
`4(w − 1)·B` is what `σ`'s end slopes take up. So the arc is an exact rational quartic with triple
knots, `C¹` by its knots, whose weights are
`1 − 4(w − 1)²·t²(1 − t)²`. Checked numerically at arcs whose one-span
weight is 100, 999 and 6e5: the jump, relative, at most 1.2e-15, the
residual 1e-15, every control weight in 0.88 to 1. It is not built, and
`crates/geom-brep/README.md` C1 says the arc is a rational quadratic.
