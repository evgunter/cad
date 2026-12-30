---
id: two-sections-that-leave-a-touch-along-one-tangent-are-undecided-in-the-census
kind: issue
title: Two sections that leave an edge's touch along one tangent are undecided in the contact census
status: open
opened: 2026-12-30
priority: P2
cost: M
---

**The finding.** An edge that touches a curved face is cut at the touch, and
where the material keeps them, two section curves start at the new vertex
along one tangent. The body is right: its volume, tier 3
(`topo::validate_geometric`) and its mesh hold. The contact census (tier 3′,
`topo::validate_pseudomanifold`) reads no pair of those edges or of their
faces at the vertex: `CensusEscalated` with predicate
`geom_brep::MeetRead::Stretch` for the edges, and `CensusUndecidable` for the
faces. The gate that a Boolean finishes by does not ask the census, so the op
builds.

**Measured** at ε 1e-9:

- two unit rods, the second about `(1, 1)` and tipped 0.05, 0.2 or 0.5 about
  `y`, whose seams stand on the other's wall: `a ∪ b`, `b ∪ a` and `a − b`
  are undecided, and the two that keep one side of the sections (`a ∩ b`,
  `b − a`) pass. With both rods' seams turned 0.3, so that no seam touches,
  all pass;
- a wedge whose corner edge touches a cylinder's, a cone's or a ball's wall:
  undecided in 2 of the 4 ops that build at an opening of −45°, and in 1 at
  110° and 135°; at 20°, 45° and reflex all pass.

`parallel_cylinder_join::seams_lying_on_the_walls_read_the_axes_across_the_region`
(`crates/sweep/tests/parallel_cylinder_join.rs`) holds the first, and takes
an undecided census there.

**Why.** `geom_brep::curve_pair::meet` does not separate two curves that
share a point and a tangent: it finds points along the stretch where they lie
within the band and nothing says that they are one meeting. It is the reading
that `work/restfront/a-kiss-of-two-smooth-splines-on-one-loop-is-undecided.md`
records for two sides of one loop.

**Done when** two edges that leave a shared vertex along one tangent are read
by their curvatures there, and the row asks for tier 3′.
