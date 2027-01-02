---
id: a-ruling-tangent-to-an-elbow-past-the-rods-end-settles-no-crossing-further-on
kind: issue
title: A rod's ruling that is tangent to an elbow's torus past the rod's end settles no crossing further along it
status: open
opened: 2026-12-26
priority: P2
cost: M
---


Filed by the TANG nested-rim lane (PR 11498). The rod is `x² + y² ≤ 1`,
`0 ≤ z ≤ L`. The elbow has the rod's radius, bend radius 3, and starts on the
rod's own circle slid 0.3 past its end at `z = L + 0.3`, bending back into the
rod toward `+x`. At `620ab4c5381`, ε 1e-9:

- `L = 2` builds in every operation, and the union at `L = 3.1` too, at the
  quadrature's volume.
- `L = 3.3` and `L = 5` refuse `CurvedPierceUnsupported` on the rod's seam
  ruling, both orders (every operation at `L = 5`, the union at `L = 3.3`).
  So does the union at `L = 5` with the seams turned by 0.7. With the seams turned a quarter turn, where they are the rulings
  through the neutral points and cross nowhere, `L = 5` builds, at 24.44215600
  against the quadrature's 24.44215600.
- The same elbow moved 0.4 aside, whose rulings are tangent to nothing, builds
  at `L = 5`.

A ruling at `x` meets the torus where `w²(w² − 12x) = 0`, `w` from the elbow's
circle: a double root past the ruling's end, at `w = 0`, and one simple
crossing inside the edge at `w = √(12x)`, which is what is refused. Read as
`crates/topo/src/boolean/reduce.rs`'s `SpanVerdict::Unsettled`; which reading
of the line against the torus the double root spoils was not traced. The double
root is outside the span, so it is no root of the edge, and the pair's shared
meridian states it in closed form.
