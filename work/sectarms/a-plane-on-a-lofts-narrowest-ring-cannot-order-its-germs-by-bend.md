---
id: a-plane-on-a-lofts-narrowest-ring-cannot-order-its-germs-by-bend
kind: issue
title: A plane exactly on a round loft's narrowest ring has no bend to order its germs by, and past that its section is not traced through the double point
status: open
opened: 2026-12-25
priority: P2
cost: H
---

Split out of `sectarms/a-plane-that-only-reaches-a-lofts-widest-or-narrowest-station-refuses`
(its first line). A round loft of degree 1 with radii 1.4, 1, 1.4 at z = 0, 1, 2,
split by y = 1 at eps 1e-9, refuses `SectionGermsUnordered { Singular }`.

**First stop.** At the vertex on the ring two walls' sections leave along one
tangent, and `crates/topo/src/splitting/insert.rs` (`section_chords`,
`section_bend`) orders them by `geom_brep::implicit_graph_acceleration`, which
is poison on a spline surface (`crates/geom-brep/src/implicit.rs`,
`implicit_hessian_form`).

**Next stop, traced in a scratch copy.** With the bend read off the chart's jet
(t = a·S_u + b·S_v, bend (a²·S_uu + 2ab·S_uv + b²·S_vv)·N / (N·across)), the
four bends are ±2.5 per metre and the germs order. The split then refuses
`WallSection(Section(Pinched { BoundaryRead::Crossing }))`: the section of each
wall crosses itself at the ring, a double point the tracer does not walk
through. It is the stop that the widest ring has. The five-station loft
1, 1.4, 1, 1.4, 1 at y = 1 answers the same twice over.

**The twin of two cones** gets past the germs and refuses
`Join(OpenConicChord { Hyperbola })`.

**What a finished answer is**: two solids that touch at a point on one side,
0.41786 together, and one solid of 8.71371 on the other. At 1 + 30·eps the
split gives those two volumes.

**The boolean needs no such bend yet.** Its two readers of the same poison are
`bend_of` (`boolean/vtxfac.rs`), consulted only where one vertex pierces a face
in two runs with germs along one ray, and `tangent_relative_side`
(`boolean/sectors.rs`), reached only for a glued touch, whose locus is read for
planes and cylinders alone (`geom_brep::tangent_locus_kinds`). Lofts and bars
of a cove section, which have a cusp at each tip, build against blocks, slabs
and lofted walls at 1e-9 with the poison asked for and not used.
