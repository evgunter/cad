---
id: an-arc-rim-of-two-walls-is-read-off-their-copies-and-not-the-edge
kind: issue
title: An arc rim of two spline walls is read off the walls' own copies of it, which have to be one row number for number
status: closed
opened: 2026-12-24
priority: P2
cost: M
closed: 2026-12-24
branch: boxfinish/an-arc-rim-is-read-on-its-edge
pr: 10925
refs: [an-enclosure-carrier-holds-point-weights-and-knots]
---

C7 (`crates/geom-brep/README.md`) compares each face with the edge and never with the other face's copy of it. Along a line or a spline edge the whole-edge reader does (`net_cover` in `crates/geom-brep/src/contact.rs`). Along an arc rim it does not yet: `rim_cover` reads the row the two charts hold, and gives no class where their numbers differ (`Posed::same_row`). Against a plane (`rim_plane_cover`) no two copies are compared, but the row read is the wall's and not the edge's.

**What it costs.** Two walls that meet along an arc in copies that differ in the last digit, or that are held in intervals, get no class from this reader. A crease can still be carried by the turn bound. A smooth join there is unread.

**Over a box the class at an arc rim parts from the witness's.** The copies are compared by `SpanLocate::same_structure`, which reads the value channel and answers yes only for two points that are one real. Measured on a cylinder wall over the wall that runs on below it, and beside the annulus square to it, each holding its own copy of the unit arc, the size a parameter (`an_arc_rim_in_two_copies_is_not_read_over_a_box`, `crates/geom-brep/src/contact.rs`):

| scalar | the class | its record |
|---|---|---|
| `f64` | read (a touch, a crossing) | the reference |
| `Sym<Interval>`, a box of no width | the same | the same, decision for decision |
| `Sym<Interval>`, ±1e-9 and ±1e-6 | not read | empty |

Main reads the same, line for line (run on `58978b56f8`, 2026-12-24), so the edge rule neither made this nor cures it.

So a run over a box takes another route at such a rim than its witness does, which is what this rule removed for lines and splines.

**No lofted document reaches it today.** A section that holds an arc has weights that are cosines, and over a box those are no single numbers, so the loft is refused before a wall exists (`work/inlane/an-enclosure-carrier-holds-point-weights-and-knots.md`). Measured on a disc, a half disc and a corner rounded at a fixed or a boxed radius, over three sections, smooth and in slabs, at ±1e-3, 1e-5 and 1e-7: no leaf certifies, on main or beside this rule. Only lofts were tried. It comes to matter when that limit goes.

**What is in the way.** The reader multiplies polynomials in one parameter. A line's or a spline's image runs along the chart at a constant rate, so the edge and the row share theirs. An arc rim's runs by its sub-arc map (`Pcurve::IsoArc`), so the edge's tangent has to be written in the row's own parameter on each sub-arc, or the row in the arc's half-angle. The sample points read an arc rim about the edge already (`EdgeOnRow`).

**Done when** `rim_cover` and `rim_plane_cover` are gone, or read the edge's own curve, and two copies of an arc that differ in the last digit read the class they read when equal.

## Built (2026-12-24)

An arc rim is read about the edge's own circle, by the reader of a line's row and a spline's (`net_cover`, `plane_cover`). On each stretch the circle is a polynomial in the half-angle about the stretch's middle, and the row's place is a quotient of two linear functions of it, so the wall's forms are polynomials there too (`Bend`, `crates/geom-brep/src/contact.rs`). The comparison of two copies is gone, with the functions that made it and `SpanLocate::same_structure`. Two copies on other sub-arcs, in other end weights and in every pose read one class, at `f64` and over a size of ±1e-9 and ±1e-6 (`two_copies_of_an_arc_read_one_class_over_a_box`).

An arc rim with no stored row is read along the image its derivation certifies (`walk_of`, `crates/topo/src/edge_wedge.rs`), so none is left unread for want of one.

**What changes class** (old reader beside the new one, default ε, `f64`, hosted, 2026-12-24). In the fast sets of `geom-brep`, `topo`, `sweep`, `step-import`, `editor-core` and `mesh`, no body. In the slow sets of `topo`, `sweep`, `step-import` and `mesh` (13,505 of 13,506 tests; the last had not ended after 44 minutes), one: a lens blade joined to its sheath (`a_sheath_on_its_blade_stops_where_its_walls_touch_on_the_rim`), at both of the rims they share. On each, the walls' copies differ in one coordinate of one control point, `1.4e-17` against `-1.4e-17`, so neither had a class. One now reads a crossing: the sines of the walls' own normals at 41 places along it are all of the sign read, from `0.006` to `0.033`. The other reads mixed: its walls touch at two points, and the sines change sign twice. The comparison stopped at the first; that the second had no class before follows from its rows. The union refuses at the second as it did.
