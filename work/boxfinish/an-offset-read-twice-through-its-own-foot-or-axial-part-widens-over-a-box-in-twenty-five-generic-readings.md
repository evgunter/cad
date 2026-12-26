---
id: an-offset-read-twice-through-its-own-foot-or-axial-part-widens-over-a-box-in-twenty-five-generic-readings
kind: issue
title: Over a box, a margin that holds an opaque value is read on its own interval, so readings that take an offset twice (x - a(x.a), x + d t at a foot) stay undecided there
status: open
opened: 2026-11-28
priority: P2
cost: M
---


Found by `boxfinish/wall-roots`'s second sweep (PR 7724's review, item
4). That PR fixed the class in `geom_brep::curve_face::line_quadric`
(`Moved::nearest`, `Moved::along`, `wall_quadratic`) and in `pose.rs`'s
drift rung, and SPLICE holds the torus arm
(`work/splice/line-torus-quartic-reads-its-closest-approach-off-an-offset-that-counts-the-start-twice.md`).
Everything below was read from the code, not measured on a fixture.

**The class.** A norm or dot of an offset built from a box-carrying
input `x` and a parameter derived from that same `x`:
- the axial part's complement `x − a·(x·a)`;
- a point at a foot, `x + d·t` with `t = −(x·d)/|d|²`.

Over an enclosure, `x` is read twice and the cancellation is lost. A
single-read spelling exists in each case: `|x × a|` for the distance
from an axis, `|x × d|²/|d|²` for the square across a line, and
`x·(v − d(d·v)/|d|²)` for a dot. Where the foot is clamped to a span,
the two readings are met (`Real::meet_readings`), as PR 7724 does.

**Hits whose result reaches a decision** (owner by
`work.py territory`):

| site | decision | owner |
|---|---|---|
| `geom_brep::implicit::axial_radial`, under `implicit_residual` (cylinder, torus) and `cone_elevation` | every on-surface reading built on the implicit residual | germ |
| `geom_brep::ssi::enclose::axial_split` (cylinder, cone, torus box residuals) | the SSI box sign (met with a mean-value form, which narrows the loss without removing it) | ssiarith, ssiedge |
| `geom_brep::curve_face::end_root::is_the_circle` | `END_ROOT_RIM_CARRIER` | splice |
| `geom::curves::Line::distance_within` (`|p − foot_within(p)|`), `geom_core::line2::Line2::distance_within` | read by the rows below | germ, splice |
| `topo::solid_contain::vertex`, `edge_clearance`, `wall_elevation` | the ray's vertex, edge-clearance and wall-elevation margins | inside |
| `topo::contain::curved_interior_placement` | `ruled_face_containment` | inside, reachhold |
| `topo::census::distance` | `Margin::of(distance_within)` | atrest, censusread |
| `topo::ray_walk::segment_distance` (3D and 2D) | the boundary pre-pass band test | planar |
| `geom::curves::on_carrier` `distance_within`, circle arm (`v = w − axis(w·axis)`) | the circle gaps read by `solid_contain`, `ring_path`, `sphere_region` | conic, onecopy |
| `topo::boolean::reduce::junction_end_held` | `junction_end_on_rim` | the boolean programs |
| `topo::boolean::section_cert::cone_sphere` (`d = |δ − w(δ·w)|`) | `section_cone_sphere_generator` | the boolean programs |
| `topo::boolean::ops::interior_cuts::meridian_chord` (`|k − n(n·k)|²`) | `bool_sphere_cut_meridian_crosses` | the boolean programs |
| `topo::ring_path::ruled_paths` (`|wt|` off `param_and_offset`) | `split_ring_path_turn` | germ, onehome, oneround |
| `topo::offset_axial::cap_pair_corner` | `offset_axial_cap_pair` | shell |
| `topo::pcurves::decision::half_turn_off` | `pcurve_singular_sheet` | charttail |
| `topo::sector_shape::apex_extrema_inside`, `tangent_extrema_inside` | `SECTOR_APEX_TILT`, `bool_sector_partner_tilt` | (unowned) |
| `topo::splitting::order::in_plane_frame`, `splitting::containment::walk_schedule`, `topo::sphere_region::contains` (the box on the normal or axis, read twice) | each its `decide` | gauge and the boolean programs; orbit |
| `geom_brep::curve_pair::pose::coplanar_circles` | `row::CENTRES`, `RADII` | cpair, onecopy, planar |
| `geom_brep::intersect::section_bounds::sphere_cylinder_cos` (at `Interval` only) | the finish floor's positivity | (unowned) |
| `geom_brep::props::curved::torus_classify` | `props_meridian_fit` | nearpoint, spiricarm |
| `sweep::blend::surgery::arc_within` | `ARC_CLEAR` | band |

**Hits whose result reaches only a bound or a charge:**
- `geom_brep::implicit::implicit_hessian_form` and `scan_arc`;
- `pcurve_cache::chart_distance`;
- `curve_face::circle_torus::axes`;
- `intersect::separation_swing`;
- `extent::turn_lever`;
- `geom::cover::segment_range`;
- `curve_pair::pose::window::along_b`;
- `pair_section::cylinders::region_span`;
- `curve_pair::polish::held_across`;
- `tangent::tangent_step_bounds`;
- `sweep::blend::surgery::piece_distance`, `arc_along`, `arc_distance`;
- `topo::link::to_segment` (callers not traced).

**Not this class:**
- direction-only reads (normalized): `implicit_gradient`, `ring_path::chart_normal`, `solid_contain::wall_crosses_by_turn`, `props::curved::torus_chart_loop` and `pcurve_cache::sphere_meridian_direction`;
- `f64`-only code: `mesh`, `step-import`, `conic_oracle`, `line_incidence`, `ssi::jet`, `topo::boxes`;
- no derived parameter: `injective::gradient_norm`, `projected_envelope`, `tangent::circle_span_bounds`, `geom::cover::circle_about`.
- `geom::curves::Line::distance` and `height_and_distance` already take the cross form.

**What the patterns could not match:**
- a cancellation spread across a quadratic form, such as `line_quadric::apex_root_spread` (twice-read, but a spread bound);
- twice-reads through box types that are not `T: Real` (`ssi::enclose`'s `[Interval; 3]` helpers beyond `axial_split`).

Each fix is its owner's. Say what moved at `f64`, and keep any pin that reads the old bits.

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

## Re-judged with the read door on (2026-12-23): the door reads the shapes where it reads at all

Measured on PR 9973 by a scratch probe at `Sym<Interval>` with one
parameter boxed: the value's own interval, the read door's enclosure
(`door_bracket`, what a decision's sign is read on) and the members'
range at `f64` (401 samples).
A point 0.61 from a tilted axis, moved by `±0.1`:

| shape | members | value's interval | read door |
|---|---|---|---|
| `|x − a(x·a)|` (axial part) | `[0.5374, 0.7006]` | `[0.5127, 0.7332]` | `[0.5367, 0.7012]` |
| `|x + d·t|` at a foot, free or clamped to a run it is inside | the same | the same | the same |
| the same, the clamp binding | `[0.6547, 0.8222]` | the members' | the members' |
| `(x + d·t)·v` | `[0.1634, 0.2745]` | `[0.0901, 0.3478]` | the members' |

At `±1e-3` the door reads each at its members' range to four digits.
What the class costs a decision is gone where the door reads the margin,
with no site re-spelled. The shapes were measured, not each of the twenty-five
sites. A site that runs at plain `Interval` over a chart cell, past a
lift out of the leaf's expression, is
`tier-3s-lanes-lift-a-box-value-to-plain-interval-before-reading-it`'s.

### Where the door declines (why this row is open)

The door reads a margin only through an expression it can enclose. One
that holds an opaque value (a crossing found by iteration) it does not,
and the value's own interval is the read, spelling and all
(`Real::meet_readings` in `geom-core` states the class). A unit slab of
height `1 ± h` less a round rod leaning half a radian, by
`topo::subtract` at `Sym<Interval>` with the shipped rules, is such a
body. Its undecided asks, each with whether its margin reaches an opaque
node (a scratch log, PR 9973):

| predicate | undecided, `h = 0.25` | widest |
|---|---|---|
| `curve_carrier_piece_clear` | 624 | 0.51 |
| `curve_foot_nearer` | 334 | 5.1 |
| `side_at_infinity_vertex` | 3 | 0.50 |

All reach one. `side_at_infinity_vertex` is a site of the list above
(`topo::solid_contain::vertex`); the first two are the foot readings the
curve sites ask through. So the class still costs decisions there. Not
shown: how many of these a narrower spelling would decide, which is the
first thing to measure at a site before it is re-spelled.

## Merged from `the-ray-walks-curved-and-fallback-readings-subtract-an-aim-from-a-carriers-own-origin` and `three-values-read-wide-over-a-box-make-half-the-tour-drives-undecided-asks` (2026-12-24, tracker clean-up)

All three rows were re-judged on 2026-12-23 and stay open for one reason: where a margin holds an opaque value, the read door declines and the site's own interval is the read. All three were measured on one body, the slab `1 ± h` less a round rod leaning half a radian, by `topo::subtract` at `Sym<Interval>`. Its undecided asks, beyond the ones above:

| predicate | undecided, `h = 0.25` | `h = 0.45` | widest |
|---|---|---|---|
| `side_at_infinity_edge` | 4 | 4 | 1.3 |
| `side_at_infinity_edge_span` | 0 | 2 | 7.1 |
| `side_at_infinity_winding` | 0 | 2 | 5.1 |
| `side_at_infinity_vertex` | 3 | 0 | 0.50 |
| `curve_carrier_clear` | 102 | 0 | 3.2 |
| `curve_pair_span_end_chord` | 63 | 0 | 3.5 |
| `curve_carrier_gap` | 45 | 0 | 5.5 |

- **More sites of the class**, read from the code: the ray walk's carrier roots, `wall_crosses_by_turn`, `edge_clearance`, `root_outward`, `curved_edges::passes`, `ray_passes_beside` and `EdgeMeets::vertex` (`crates/topo/src/solid_contain.rs`), and the fallback aim (`crates/topo/src/stands.rs` `planar_interior_point`).
- **First step:** on that body, measure which of these asks a narrower spelling would decide. No site is re-spelled before that.
- **Beside it:** `an-opaque-value-that-encloses-its-real-over-the-box-is-not-told-from-an-iterate` (READREACH) is the door's half.
