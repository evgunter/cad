---
id: an-arc-rim-of-two-walls-is-read-off-their-copies-and-not-the-edge
kind: issue
title: An arc rim of two spline walls is read off the walls' own copies of it, which have to be one row number for number
status: open
opened: 2026-12-24
priority: P3
cost: M
---

C7 (`crates/geom-brep/README.md`) compares each face with the edge and never with the other face's copy of it. Along a line or a spline edge the whole-edge reader does (`net_cover` in `crates/geom-brep/src/contact.rs`). Along an arc rim it does not yet: `rim_cover` reads the row the two charts hold, and gives no class where their numbers differ (`Posed::same_row`). Against a plane (`rim_plane_cover`) no two copies are compared, but the row read is the wall's and not the edge's.

**What it costs.** Two walls that meet along an arc in copies that differ in the last digit, or that are held in intervals, get no class from this reader. A crease can still be carried by the turn bound. A smooth join there is unread.

**What is in the way.** The reader multiplies polynomials in one parameter. A line's or a spline's image runs along the chart at a constant rate, so the edge and the row share theirs. An arc rim's runs by its sub-arc map (`Pcurve::IsoArc`), so the edge's tangent has to be written in the row's own parameter on each sub-arc, or the row in the arc's half-angle. The sample points read an arc rim about the edge already (`EdgeOnRow`).

**Done when** `rim_cover` and `rim_plane_cover` are gone, or read the edge's own curve, and two copies of an arc that differ in the last digit read the class they read when equal.
