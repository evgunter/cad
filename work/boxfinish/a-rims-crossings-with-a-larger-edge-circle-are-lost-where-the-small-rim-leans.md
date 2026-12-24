---
id: a-rims-crossings-with-a-larger-edge-circle-are-lost-where-the-small-rim-leans
kind: issue
title: rim_wedge::crossings answers Some([]) for an arc of a 1 m circle that crosses a 5 µm rim twice where the rim leans: one plane is judged by the edge's swing alone
status: closed
opened: 2026-12-24
closed: 2026-12-24
branch: boxfinish/a-rim-asks-the-curve-pair
priority: P1
cost: M
---

Found by the review of PR 10412, whose fault this is a sibling of. On main, at
`f64`. Shown at the function. **Not shown to reach a body.**

`crates/topo/src/rim_wedge.rs` `crossings`, `Curve3::Circle` against `Locus::Rim`,
takes the arm for circles in one plane only where the EDGE circle's swing over the
rim's plane may be zero. It never asks the rim's swing over the edge's. An edge that
is an arc of a circle of `1 m`, against a rim of `5 µm` standing on it:

- at every lean of the rim tried from `1e-8` to `1.8e-4`, either way:
  `Ok(Some([]))`. The edge's swing is definite, so the arm across planes puts its
  candidates on the line where the planes meet, about the small rim's centre, and
  `on_locus` drops them;
- at a lean of 0 and `1e-9`: two;
- with the roles swapped: two, at every lean.

An empty answer refuses nothing, so whoever reads it goes on. `reach_as` takes these
for its cuts, and `touch` and `departures` read those.

Repro: `review_a_leaning_small_circle_keeps_both_crossings_in_either_role`, on the
branch `review/leaning-pair` (`ec17bcef4e`), in `rim_wedge.rs`. It prints.

## Owed

`geom_brep::curve_pair` answers this question already, and reads two conics in one
plane where EITHER's swing is in the zero (`pose.rs` `conic_conic`). Whether
`rim_wedge` can ask it, and keep no solver of its own. If not, why, and the same
test of one plane here. Then any other solver that chooses between one plane and two
from one side's swing, and whether a body loses a meeting by it.

**Closes when** the repro is a row that asserts two in both roles at every lean.

## 2026-12-24: cured

`crossings` asks `curve_pair::meet` for every kind of edge, and `rim_wedge` has no solver
left. The repro is `coplanar_circle_rows::a_leaning_small_circle_keeps_both_crossings_in_either_role`.

**It does reach a body.** A ring of radius `5 µm` with a rounded top, and a peg in its hole
whose top runs out over the rim along an arc of radius `1 m`, leaning `5e-5`: both of the
arc's meetings with the rim were lost, and the glue door answered `Junction` for the ring and
the peg, and `Unrouted` for the peg and the ring. The union refuses later in either order.
The row is `a_body_on_a_rods_cap_glues_as_its_rim_reads::a_top_running_out_over_a_small_leaning_rim_is_no_junction`.

**No other solver was found** that chooses one plane or two from one side's swing.
`validate`'s `segments_meet` takes its plane from the face. `ring_path`'s `plane_roots` reads
the piece across the arc's plane alone, but both curves lie on one surface, so a root there
is on the arc's conic; read, not measured.
