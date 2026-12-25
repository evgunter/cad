---
id: the-census-reads-an-edges-direction-off-its-two-ends
kind: issue
title: The census reads an edge's direction off its two vertices where the ray's pass reads its stored line
status: closed
opened: 2026-11-15
closed: 2026-12-23
priority: P2
cost: M
refs: [6958]
pr: 9973
---

Left by the aimed-ray unit (PR 6958), disclosed in its body and raised by
its second review.

**What is there.** One file holds an edge's direction in two forms.
The census's exact sweeps read `EdgeGeo` (`crates/topo/src/census.rs:348`),
whose direction is the difference of the edge's two vertices
(`line_edges`, `census.rs:2377`). The ray's edge pass (`line_passes`,
`census.rs:11493`) reads the edge's stored line (`edge_line_span`,
`census.rs:2354`), since PR 6958.

**Why it was left.** The PR's author: a direction taken from the carrier
with ends taken from the vertices disagrees with itself by the body's
tolerance, and the census's sweeps read from both ends and intersect.
Not measured.

**Why it matters to this track.** Over a parameter box a vertex
difference carries the box twice, where a stored line's direction does
not once the sweep doors store the direction they were handed
(`the-extrude-mints-its-plane-normals-and-a-cylinders-u-ref-through-arithmetic-over-the-box`).
Until then the two agree: the door mints an edge's line from its two
boxed ends.

**What closes it.** After the doors store exact edge directions: measure
which census readings over a boxed door body are wide only because
`EdgeGeo` reads two ends, and either read the stored line there or say
why the two-end reading is the right one for the exact sweeps.

## Evidence (2026-11-15, the ray-readings unit's sweep)

Swept for "a difference of two points that share a boxed term, then a
three-component dot, cross or norm" over `census.rs`'s production code
(branch `boxfinish/ray-readings`). Read from the code, none measured
over a box. Beside `edge_geo`'s `chord = p1 − p0` (the source of
`e.dir` in `wedge`, `lines_frame`, `parallel_reading`, `meeting_point`,
`overlap_gap` and `edge_in_curved_face`), the same shape reads:

- a point of a face against that face's plane origin
  (`geom::plane_offset(f.origin, f.normal, p)`): `pair_holds_point`,
  `pair_holds_edges`, `pair_vertex_face`, `pair_edge_face`,
  `confirm_edge_face`, `distance`, and `meeting_point`'s
  `(f.origin − e.p0)·f.normal`;
- two points of one edge: `pierce_inside` (`chord`, `q_hi − q_lo`),
  `edge_crossings` and `meetings` (`b − a`), `arc_interiors_meet`,
  and `pierce_span`'s `r0 − r1` (a scalar difference of two residuals
  that each carry the plane's origin);
- two stored vertices or ends: `pair_vertex_vertex`,
  `confirm_vertex_vertex`, `any_boundary_vertex_at`,
  `pair_vertex_curved_edge`, `line_segments_meet`, `overlap_gap`,
  `meeting_point`'s `a.p0 − b.p0`, `half_edge_tangent`, `round_face`;
- a cover against its axis origin after two projections:
  `curved_same_side_pairs` (`lo − base`).

`ee_lines_closest` is read by the ray too (`line_passes`). There its
four end pairs are intersected (`both_enclose`), so the lower end of a
gap is the best of the four and a ray clear of an edge stays clear;
measured on the door's slab, it is not what stops a ray.

## Parked on the read door (2026-12-06)

ERROR-DESIGN E12 (Ev, PR 7852): over a box a read encloses the
value's expression, and no site is re-spelled for the box's sake. This
row schedules a re-spelling, so it waits for the door and is re-judged
with it: whether the defect is still there with the door on, and
whether what remains is the door's or the site's
(`sites-re-spelled-for-a-boxs-sake-are-not-re-judged-once-a-read-encloses-the-expression`).

## Closed (2026-12-23): two ends sharing a boxed term read exactly

Measured on PR 9973 by a scratch probe at `Sym<Interval>` with one
parameter boxed: the value's own interval, the read door's enclosure
(`door_bracket`, what a decision's sign is read on) and the members'
range at `f64` (401 samples).
An edge of a cap whose height is boxed `±0.1`, its direction the
difference of its two ends: the component along the box reads
`[−0.2, 0.2]` on the value and `[0, 0]` at the door, and the chord's
length `[1, 1.0198]` and `[1, 1]`. The shared term cancels in the
expression, so no census decision is wide because `EdgeGeo` reads two
ends. The two-end direction then stands for the reason it was left:
the exact sweeps read from both ends and intersect, and a direction
taken from the carrier disagrees with those ends by the body's
tolerance.

**Where the door declines** (a margin that holds an opaque value;
`Real::meet_readings` in `geom-core` states the class) the wide length
would be the read. No site is known to lose there: on a boxed slab less
a tilted rod, whose crossings are such values, no predicate of the
census is among the undecided asks at `± 0.25` or `± 0.45`, and a boxed
slab with one opaque corner validates over `± 0.3`.
