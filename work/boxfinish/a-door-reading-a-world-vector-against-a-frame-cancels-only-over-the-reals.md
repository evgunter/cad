---
id: a-door-reading-a-world-vector-against-a-frame-cancels-only-over-the-reals
kind: issue
title: A door reading a world vector against a frame's axes (v·u, v·v) over a box stores an enclosure of zero the products cancel only over the reals
status: open
opened: 2026-12-21
priority: P2
cost: E
refs: [a-boxed-vector-extrusions-walls-carry-the-vectors-width]
---


Found by the review of PR 9690 (`boxfinish/boxed-vector-walls`).

The class: a door takes a world vector over a box and reads it against
a frame's axes (`v · u`, `v · v`, `v · w`). Each coordinate is a sum of
products of the boxed value with the frame's components. Where the
truth is fixed, the sum cancels over the reals and in the expression,
but not in the value's enclosure. A vector normal to a sketch turned
0.4 about `x`, over `n · [0.95, 1.05]`, reads its in-plane coordinate
as an enclosure of zero about 0.07 wide. This is the same shape as
`v / ‖v‖`, which divides by a length the box moves.

PR 9690 closes the case where a coordinate is zero. `extrude`'s
vector arm spells a coordinate its expression proves zero as zero
(`Expression::proves_zero`, the licence `profile`'s `axis_of` uses).
Its rows on a tilted plane
(`a_slab_along_a_boxed_vector_normal_to_a_tilted_plane_stores_exact_walls`
and the leaning row beside it, which leans along the axis the plane
was turned about) hold that.

A coordinate that is not zero keeps its uncancelled products, so a
vector leaning any other way over a boxed rise on a turned plane still
refuses, loudly, where the profile holds an arc, whose strut is then not
shown on its wall
(`a-leaned-arcs-wall-over-a-boxed-lean-is-not-shown-to-hold-its-strut`).
A profile of lines builds where those widths still decide its corners, its walls' normals and struts as wide as the
uncancelled products (1.8 half-widths of the box on a strut). Where they
do not, it refuses `SliverJoin` at a corner that every member builds: a
holed five-sided profile on a plane turned about x and then y, along
`(0.7, -0.4, [0.95, 1.05])` (PR 10404's review; on `xy` it builds). The delta read of PR 9690
measured it: on `tilted()`, a lean along sketch y gives a margin of
`[5.5e-10, 3.59e-2]`; on a plane turned about a generic axis, a lean
along x gives `[0, 3.09e-2]`. Every member builds at `f64`.
`a_vector_leaning_across_a_tilted_planes_turning_axis_over_a_boxed_rise_builds_from_lines_alone`
pins today's truth, both halves. Reading the coordinates through the read door is
what would close it; the row is then re-cut to hold its members.

Not yet looked at, the reviewer's two places:

- `crates/sweep/src/skin.rs`: the path tangents (`UnitVec3::new(path.derivative_at(at), SWEEP_PATH_TANGENT, band)`) and every station frame read against them;
- every caller of `swept::Placing::direction` and the other frame reads in `swept.rs` that take a world vector rather than a sketch one.

What closes it: a sweep of those two places with a hit list. For each
hit where the truth is fixed over a box, a row, and the same spelling
(or the read door) where the row goes red.
