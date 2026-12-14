---
id: a-concave-crease-between-a-cylinder-and-a-plane-beside-a-seams-vertex-refuses-departure
kind: issue
title: A concave crease between a cylinder and a plane beside a seam's vertex refuses Departure once the seam is read
status: open
opened: 2026-12-10
priority: P0
cost: M
refs: [no-first-order-separator-parts-a-tangent-seam-ruling-at-any-depth, the-departure-arm-refuses-valid-bodies-at-the-merged-gate]
---

## Finding

Measured by EMBEDSMOOTH's lane `embedsmooth/tangent-seam` (2026-12-10),
release, with a temporary probe calling `topo::clearance::embedded` on
the bodies of `crates/editor-core/tests/intent_s6_d_tangency.rs` and
`intent_s6_e_traced_on_a_face.rs` (30 readings). Once a pair across a
`Seam` is read at second order (`seam_parted` in
`crates/topo/src/injective.rs`), no reading refuses across a seam, but
none goes Embedded either. Each now refuses `Uncertified { Departure }`
across a different edge:

- **Cylinder/Plane across a `Crease(Concave)`** near the seam's vertex,
  the bulk: `7v3 × 8v3` across `14v3` near vertex `11v1` (the departure
  refining the second face to the depth floor); `3v1 × 11v1` across
  `12v3`; `4v1 × 11v1` across `11v3`; `3v1 × 10v1` and `4v1 × 10v1`
  across `10v3`; `3v1 × 8v7` across `22v1`.
- Plane/Plane at vertex `8v1`.
- Plane/Cylinder across a `Crease(Convex)` at `21v1`.

Not traced further. The cylinder's cell beside the seam's vertex is the
reflex-corner cell of
`a-cell-beside-a-reflex-chart-corner-on-its-unshared-clip-names-no-zero`,
so where the cell is presented, and whether the carrier arm
(`creased`) offers a sign on its corner piece, is the first thing to
read. These are gate-only refusals: the tests pass on main.
