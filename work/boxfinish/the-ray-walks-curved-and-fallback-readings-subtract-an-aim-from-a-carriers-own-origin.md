---
id: the-ray-walks-curved-and-fallback-readings-subtract-an-aim-from-a-carriers-own-origin
kind: issue
title: The ray walk's curved-carrier readings and the fallback aim subtract two points that may share a boxed term; none is measured over a box
status: open
opened: 2026-11-15
priority: P2
cost: M
refs: [the-side-readers-ray-rides-the-body-it-reads-over-a-box]
---


Found by the ray-readings unit's sweep
(`an-aimed-rays-other-readings-still-carry-a-moving-faces-box-twice`,
branch `boxfinish/ray-readings`). That unit re-posed the two
readings that are arithmetic identities on planar bodies (the loops'
turn, the aim's step). These have the
same shape, "a difference of two points that may share a boxed term,
then a three-component dot, cross or norm", and are **read from the
code, not measured**: no sweep door finishes a curved body over a box
today, so no ray reaches them there
(`work/inside/a-whole-turn-circle-cap-refuses-corrupt-loop-over-a-box-where-f64-answers.md`).

An aimed ray's line origin `q` is its aim, a point stepped from the
aimed face. Each reading below subtracts it from another stored point
of the same face or carrier.

**In the walk** (`crates/topo/src/solid_contain.rs`):

- the carrier roots (`carrier_roots`; the finders are `geom-brep`'s,
  `crates/geom-brep/src/curve_face/line_quadric.rs`): `line_wall_roots` (`q − origin`, `wall.offset(q)`),
  `line_cone_quadratic` (`q − apex`), `line_sphere_roots` and
  `line_torus_roots` (`q − center`), read `About::Nearest`
  (the unit's item 5), and `wall_elevation`;
- `wall_crosses_by_turn`: the wall's image (`param_and_offset` of each
  vertex and of the root against the axis origin), a circle edge's
  centre against the axis (`Line::distance(center)`), and
  `edge_clearance`'s `b − a` (the sibling of `clearance_in_plane` the
  planar step now reads);
- `root_outward` (`p − apex`), the partial arms' `(p − apex).norm()`
  and `(q + d·t − anchor).norm()`;
- `sphere_chart_trim` (a rim's centre against the sphere's, both on
  one axis), in `face_geo`'s setup;
- `curved_edges::passes`: `carrier.clearance(seed)`, `carrier.foot`,
  `ray.foot`, with `seed = q + d·t`;
- `ray_passes_beside`: `(v − q)·m` and `lo − base`, a face's vertices
  and cover against the aim. Reached only where a ray runs parallel to
  a plane in band;
- `EdgeMeets::vertex`: a vertex's distance from the ray's line. Its
  width is harmless where the distance is read definitely positive,
  which is what was measured on the slab.

**On the fallback aim** (`crates/topo/src/stands.rs`,
`planar_interior_point`, taken where `loop_aim` offers none):
`line_meetings`' `(origin − m).cross(dir).dot(normal)` and
`r = m − center`.

**What closes it.** A curved body finished over a box by a door, and
per reading: its enclosure against members' `f64` values, as the
unit's rows hold the planar two
(`side_reader::boxed_brick_rows::a_moving_caps_turn_is_as_narrow_as_a_members`,
`a_moving_caps_aim_is_stepped_by_its_members_step`).

## After the fixed ray (`boxfinish/fixed-ray`, 2026-11-28)

The side reader's ray is now a place
(`side_reader::AimedLine`: the aim and direction are plain numbers,
stated in the lane), so the aimed ray's `q` and `d` in every reading
above are exact, and `q − origin`, `q − apex`, `q − center` and
`(v − q)·m` each hold one stored value against the line. Still **read
from the code, not measured**: no door finishes a curved body over a
box.

What still forms a point that carries a stored value and then
subtracts another stored value from it, left as built:

- `wall_crosses_by_turn`: the root `p = q + d·t` (`t` carries the
  wall's axis and radius), its radial frame, and each vertex's image
  against it; `edge_clearance(.., p, ..)`. The planar turn's re-posing
  (seen along the ray, about `q`) is not the same edit: the wall's
  image is laid out about `p`'s own radial, so it needs a pose of its
  own. See also
  `a-wall-crossings-chart-point-reads-tens-of-metres-wide-with-its-root-bounded`.
- `root_held(.., q + d·t, ..)` and the partial arms' `q + d·t − anchor`,
  `p − apex`.
- the planar face's in-face walk at the crossing point
  (`point_in_face(.., c.p, ..)`), taken where a face has an edge that is
  neither a line nor a circle arc, or an edge not read clear, and for a
  met edge's crossing on a face not every edge of which is a line.
- `arc_turn`: an arc's turn subtracts the arc's own stored points (its
  ends and middles) from each other.
- `curved_edges`: an unplaced gap at a curved edge still refuses the
  whole ray (`edge_gap::set_aside`), where a line edge's is now a mark
  at its passage that stops the ray only where its count reaches it.
