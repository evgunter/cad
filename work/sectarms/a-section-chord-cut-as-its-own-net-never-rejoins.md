---
id: a-section-chord-cut-as-its-own-net-never-rejoins
kind: issue
title: Section chords are cut as separate spline nets, so two arcs of one fitted curve never rejoin at a vertex that goes 2-valent
status: open
opened: 2026-11-16
priority: P2
cost: M
---


Found by both designers of the closed-loop carrier fork (PR 7042, fork row 279), by reading, not running.

## What

`chord_join::cut_arc` gives each spline section chord its own sub-net, so that every reader of the chord reads only that net. `edge_join::crease_at` reads a spline's own clamped end as a crease, and its module docs say of two such pieces that "the vertex is never joined". So when a later operation leaves a vertex 2-valent between two chords of one fitted section curve, open or closed, the join keeps it. One way this happens: `merge_faces` re-merges two faces of one surface that a seam had split, and the seam edge the loop crossed dies. The body then keeps a vertex where a dead edge happened to cross, against DESIGN's maximal edges and `[intrinsic.contingent]`.

`topo::split::split_edge` keeps both children forward on the parent's carrier as spans, and conic chords are spans of one circle. Only the section's spline chords are cut nets.

## Done when

A spline section chord is its carrier and a span, as a conic chord is (the edge door, `edge_nurbs::analytic_rung3` / `edge_piece`, already cuts its own piece). A row builds a body whose section-loop vertex goes 2-valent between two arcs of one fitted curve and shows the join removing it. Not run yet: confirm the case first with a probe (for example, cylinder ∩ ball with the ball centred on the cylinder's wall).

## 2026-12-23: a chord is its curve and a span

SECT's `a-chords-locus-certificate-is-not-its-section-components-cut-to-its-span`
leaves `chord_join::cut_arc` to the chords on a spline wall alone
(`work/sect/a-chord-on-a-spline-wall-holds-its-own-cut-net-and-is-proved-again.md`).
Every other spline section chord, open or closed, is its component's whole
carrier and a span of it, as a conic chord is. A chord that leaves its
site backward holds that carrier reflected, and
`edge_join::carried_far` reads two such chords as one curve either way
round, so the vertex between them is joined. Left here: the row of a body
whose section vertex goes 2-valent between two arcs of one fitted curve
and is joined, and the chords on a spline wall.

## 2026-12-24: the chords on a spline wall

`chord_join::cut_arc` is gone
(`work/sect/a-chord-on-a-spline-wall-holds-its-own-cut-net-and-is-proved-again.md`):
a chord on a spline wall is its component's curve and a span too, and two
arcs either side of a vertex that goes 2-valent there are joined. The row
is `sweep`'s
`a_chord_on_a_spline_wall_reads_its_sections_proof::two_chords_of_one_section_on_a_spline_wall_join_into_one_edge`:
a rod of two half walls across a loft's wall, six edges where the cut nets
left eight. A row of the same on two analytic faces is still to write.

## 2026-12-24: a parabola's and a hyperbola's chords are cut again

PR 10418 gives a plane × cone section its open conic as an exact spline arc
over the whole region, and `chord_join` cuts the chords of that arc alone
(`geom::NurbsCurve3::cut_to`). Two arcs of one hyperbola do not rejoin at a vertex that goes
2-valent. Carried whole, the bodies built and held at rest, but
`cone_join_lane::an_open_conics_cut_builds_moved_and_turned` refused to mesh
the cone cut 3 cm off its axis (`TessellateError::Triangulation`), and the two
near-axis rows took 65 s against 25: the chord's readers bound the carrier over
all of it. `work/tesslane/a-spline-edge-is-chorded-at-its-fastest-spans-step.md`
has the mesher's part. The cut goes when each reader bounds its own run.
