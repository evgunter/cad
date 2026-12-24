---
id: the-ray-walks-curved-and-fallback-readings-subtract-an-aim-from-a-carriers-own-origin
kind: issue
title: The ray walk's curved-carrier readings and the fallback aim subtract two points that may share a boxed term; none is measured over a box
status: closed
opened: 2026-11-15
closed: 2026-12-24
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

## Parked on the read door (2026-12-06)

ERROR-DESIGN E12 (Ev, PR 7852): over a box a read encloses the
value's expression, and no site is re-spelled for the box's sake. This
row schedules a re-spelling, so it waits for the door and is re-judged
with it: whether the defect is still there with the door on, and
whether what remains is the door's or the site's
(`sites-re-spelled-for-a-boxs-sake-are-not-re-judged-once-a-read-encloses-the-expression`).

## 2026-12-18: names PR 9015 changed

PR 9015 (`oneround/line-foot`) deletes `line_quadric::About`: every line
× wall, sphere and cone quadratic is read about the line's closest
approach (`Moved::nearest`), the edge door's wall and sphere included,
where they read the line's start. The wall's and the sphere's charges
(`Centred::charged`, `disc_bound`, the root slack, `over_root_slope`)
are deleted; the cone's is `line_quadric::ConeCharge` (`charged`,
`disc_bound`, `slack_at`), as on main. Read the citations above in those
terms.

**Update (2026-12-23, `boxes/one-chart-window`).** The `sphere_chart_trim`
site is deleted.

## Re-judged with the read door on (2026-12-23): the door reads the shapes where it reads at all

Measured on PR 9973 by a scratch probe at `Sym<Interval>` with one
parameter boxed: the value's own interval, the read door's enclosure
(`door_bracket`, what a decision's sign is read on) and the members'
range at `f64` (401 samples).
Every reading listed is one of these shapes, a cap or axis moved by
`±0.1`:

| shape | members | value's interval | read door |
|---|---|---|---|
| distance across an axis, `|x − a(x·a)|`, and `|x + d·t|` at a foot | `[0.5374, 0.7006]` | `[0.5127, 0.7332]` | `[0.5367, 0.7012]` |
| difference of two points sharing the box, along it | `0` | `[−0.2, 0.2]` | `[0, 0]` |
| a segment's clearance from a point sharing its height | `0.6180` | `[0.6180, 0.7892]` | `0.6180` |

Read by shape and not by site. One curved body does finish over a box: a
plate with a round hole, its radius, depth and centre each `± 0.05`,
certifies whole in one leaf.

### Where the door declines (why this row is open)

The door reads a margin only through an expression it can enclose. One
that holds an opaque value (a crossing found by iteration) it does not,
and the value's own interval is the read, spelling and all
(`Real::meet_readings` in `geom-core` states the class). A unit slab of
height `1 ± h` less a round rod leaning half a radian, by
`topo::subtract` at `Sym<Interval>` with the shipped rules, is such a
body. Its undecided asks, each with whether its margin reaches an opaque
node (a scratch log, PR 9973):

| predicate | undecided, `h = 0.25` | `h = 0.45` | widest |
|---|---|---|---|
| `side_at_infinity_edge` | 4 | 4 | 1.3 |
| `side_at_infinity_edge_span` | 0 | 2 | 7.1 |
| `side_at_infinity_winding` | 0 | 2 | 5.1 |
| `side_at_infinity_vertex` | 3 | 0 | 0.50 |

All reach one, and five of the body's nine aimed rays are set aside at
`h = 0.25`, eight at `0.45`. The body still reads its side by the rays
left. Not shown: which of these a reading that subtracts no aim would
decide.

## Closed (2026-12-24, tracker clean-up): merged into `an-offset-read-twice-through-its-own-foot-or-axial-part-widens-over-a-box-in-twenty-five-generic-readings`

The 2026-12-23 re-judging left both rows open for one reason, on one body: the read door declines a margin that holds an opaque value. The survivor carries this row's sites and its table.
