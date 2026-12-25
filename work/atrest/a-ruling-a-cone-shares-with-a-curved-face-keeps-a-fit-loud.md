---
id: a-ruling-a-cone-shares-with-a-curved-face-keeps-a-fit-loud
kind: issue
title: a fit in which a cone shares a straight run with another curved face is never quietable, and so is one with a run on a spline face
status: open
opened: 2026-12-25
priority: P3
cost: M
---

Named as a limit by PR 10818.

`topo::ContactPlaces::of` places a run along a line by the middle of each
piece of it, where the material is alike along the whole piece
(`alike_along`, `crates/topo/src/census.rs`). It leaves two runs unplaced,
so `localize` (`crates/editor-core/src/checks/at_rest.rs`) takes them for
touches that no overlap holds, and the finding carries no pair:

- **A ruling that a cone shares with another curved face.** A cone's bend
  varies along the ruling, so a cone tangent to a cylinder can pass from
  inside it to outside within one piece, and the middle does not answer
  for the rest. `sweep`'s
  `a_contact_is_placed_by_every_point_it_holds::a_ruling_a_cone_shares_with_a_cylinder_is_not_placed`
  holds that it is not placed.
- **A straight line of a spline face**, whose tangent plane may turn along
  it.

No fit is built that has either. For the cone, the piece would have to be
cut where the two bends are equal, and each part placed by its own middle.

P3: loud and unquietable, never wrong, and it takes a shared ruling.
