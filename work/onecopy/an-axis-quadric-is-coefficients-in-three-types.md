---
id: an-axis-quadric-is-coefficients-in-three-types
kind: issue
title: A wall, cone or sphere as the quadric κ|w|² + β(d·w)² + γ is a type of its own in three files
status: open
opened: 2026-12-24
priority: P4
cost: M
---

Found by the lane that gave the canonical forms one home (PR 10360),
sweeping for the shape.

Three readers hold a cylinder, cone or sphere in world coordinates as a
quadric about a point `P` and a unit direction `d`, `w = X − P`, each in
its own type with its own table of coefficients a kind:

- `crates/geom-brep/src/pair_section/ruling.rs`, `Form`:
  `κ|w|² + β(d·w)² + γ` at the scalar `T`, the cone's sign flipped so
  that the form's matrix has norm at most one.
- `crates/geom-brep/src/ssi/crossing.rs`, `Quadric`:
  `c|q|² − s(a·q)² + k` in certification arithmetic, `s` corrected for a
  stored axis that is unit only to its rounding.
- `crates/geom-brep/src/intersect/section_bounds.rs`, `Quadric`: the
  parameters a kind, with the value and the gradient formed from them in
  a match (and a plane beside the three).

A fourth is near them: `crates/topo/src/injective.rs`, `Quadratic`, holds
`k + g·w + wᵀ·m·w` about a fixed centre in certification arithmetic, with
the whole matrix. Its `cylinder` is this quadric's wall, and its `product`
of two planes, which has no axis, is why it carries a matrix.

These are not `geom_core::canonical_form`'s: that is a polynomial along a
carrier written in the surface's chart frame, and these are one point's
quadric in the world, read for its gradient and its matrix.

Done when one type holds the coefficients and each reader builds its
bounds on it, or each says in its file why it cannot.
