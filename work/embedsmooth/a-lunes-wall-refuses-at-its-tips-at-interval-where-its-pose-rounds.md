---
id: a-lunes-wall-refuses-at-its-tips-at-interval-where-its-pose-rounds
kind: issue
title: A lune's curved wall refuses CollapsedChart at its tip at Interval in three of five poses, where f64 holds it
status: open
opened: 2026-12-25
priority: P1
cost: M
---

`sweep::all a_wall_against_itself_at_its_collapsed_side::a_lunes_wall_is_embedded_at_its_collapsed_sides_at_interval` (`crates/sweep/tests/a_wall_against_itself_at_its_collapsed_side.rs`), first asked when a loft with an arc in it builds at `Interval`. Pinned red at every ε; seen at the default ε, local, 2026-12-25.

The lune is a disc segment on the chord (−1, 0)–(1, 0) lofted to its image turned 0.8 about the chord. Its one curved wall collapses at both ends of its `u`. As built and moved a hundred units out it is embedded. Turned about a generic axis, moved to non-dyadic coordinates, and mirrored, it is

    Refused(CollapsedChart { face: FaceKey(3v1), side: First, vertex: VertexKey(2v1) })

At `f64` all five poses are embedded.

**What the tip's chart lacks is the fact that its collapsed side is one point.** `spline_ends` (`crates/topo/src/injective.rs`) reads a collapsed side only where the side's point is a single number on every coordinate: a wide bracket written twice describes a set, and its two control points may be any two members. A pose that rounds makes the point such a bracket, so `collapse_end` answers `None` and `certify_self` refuses. The loft did write one point to the whole side, but the net does not say so. The weights had the same gap, and `ConstantAlong` (`crates/geom/src/surfaces/nurbs.rs`) closed it for a sweep: the skin states that it wrote one column to every row, and the operations that keep that carry the mark. A side's one point can be stated the same way. This was read in the code and fits which poses refuse; it was not traced in a run.

The same three poses refuse for the pinned corner at `Interval`, on another arm (`the-departure-arm-refuses-a-pinned-corners-pole-pair-at-interval-where-f64-holds-it`), which reads its side through the same `singular_ends`, so the two may have one repair.

Done when the lune is embedded in all five poses at `Interval` and the pin is out.

**A loft with a wall that comes to a point is refused so too** (2026-12-29, PR 12116): a square under a triangle, one side of the square going to a corner of it, with the loft's axis leaning by 0.7. Its point is a bracket at `Interval`. Upright, it is embedded at both scalars, and leaning at `f64` (`crates/sweep/tests/a_lofts_wall_that_comes_to_a_point.rs`).

**The contact reader lacks the same fact** (2026-12-30). It divides the vanishing factor out of a wall's direction at a side that is one point (`PosedRow::ways`, `crates/geom-brep/src/contact.rs`), and asks for single numbers as `spline_ends` does. So a posed wall's rims at `Interval` stay unread where `f64` reads them, and with an unread edge refused at rest `a_pinned_corners_wall_is_embedded_at_its_collapsed_side_at_interval` is red at every ε. Once the net states that a side is one point, that reader has to ask for the statement too.
