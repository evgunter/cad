---
id: a-press-fit-in-an-extruded-bore-casts-a-ray-along-the-bores-seam
kind: issue
title: A press fit in an extruded bore certifies nothing: whether the pin's end is inside the plate is asked by a ray that runs along the bore's seam
opened: 2026-12-26
priority: P1
cost: M
status: closed
closed: 2026-12-27
pr: 11851
---

A plate 1.5 × 1.5 × 0.2 with a hole of radius 0.25, and a pin 0.4 long that reads the same radius, both extruded, both placed
in the world, the pin standing 0.1 out of the plate on either side. ε 1e-9, measured on the tree with the sweep-leaf switch
deleted (which takes the assembly at its own node) and on main:

| radius boxed at | main | the deletion, up to 16 leaves |
|---|---|---|
| ± 1e-3 of itself | 1 leaf | nothing |
| ± 1e-4 | 1 leaf | whole in 4 |
| ± 1e-5 | 1 leaf | 1 leaf |
| the pin 0.5 mm smaller, each of the three | 1 leaf | 1 leaf |

Main certifies it because nothing in the document asks whether the parts fit. So the deletion loses it.

**What is open**: `geom::CarrierRead::Clear` sixteen times and `topo::CensusRead::VertexInside` once, each on `[0, about 2e-6]`.
No depth gap is.

**The cause** (traced). The census's last arm (`topo::census`, `backstop_instance_containment`) puts every vertex of each
solid to the other's material. The pin's own four are its rims' ends, at `(± r, 0, -0.1)` and `(± r, 0, 0.3)`: a tenth outside the
plate. Each is asked by a ray, and the first of the fixed directions is `+x`. An extruded circle is two half circles that
meet at `± r` on that axis, for the pin and for the bore alike. So the ray runs in the plane of the bore's two seams, crosses
the bore's cylinder on the seams' own lines, a tenth past their ends, and asks of each crossing whether it stands clear of
that line (`topo/src/solid_contain/curved_edges.rs`, `passes`). It is on it at every member, and its distance reads from zero
up. The reading is kept, since a member shown clear would go another way (`k_stats::one_sided`).

A revolved bore's rim is one whole circle, and its fit does not meet this.

## The cure

Two changes, and neither alone is enough: with either one alone a union of the assembly certifies 0 of 4 leaves over ± 1e-3 at
ε 1e-9, on main with PR 11768 in it.

- **`passes`** (`topo/src/solid_contain/curved_edges.rs`) keeps the distance from the seam's line only where the longer reading,
  at the ray's closest approach, does not find the edge clear as well. Where it does, every member reads clear, one way or
  the other.
- **A cylinder's foot** (`geom/src/chart_point.rs`) is the point itself for a point that the wall holds at every member. It was
  as wide as the box's square.

A union takes the assembly in one leaf over ± 1e-3 (`a_press_fit_in_an_extruded_bore_certifies_over_the_radius_its_parts_share`,
`editor-core`), where main certifies nothing at ε 1e-9 and 1.37e-12, and at 1e-6 the whole in two leaves.
