---
id: a-circles-centre-is-read-as-a-datum-under-the-conic-gate
kind: issue
title: A circle's centre is read as a datum in about fifty functions pinned under the conic gate
status: parked
opened: 2026-11-23
priority: P2
cost: M
blocked_on: [a-construction-whose-centre-runs-off-still-stores-a-centre]
parent: one-stored-form-waits-on-the-readers-of-a-conics-centre
refs: [7510]
---


Cut from `one-stored-form-waits-on-the-readers-of-a-conics-centre` on 2026-11-23, when its census came in at 323 production reads against the row's 90 (PR 7510, the first part: directions, cover, extent and the gate). The functions below are pinned by that PR's gate (`clippy.toml` `disallowed-methods`, an `#[expect]` on each function, `scripts/gates/conic-centre-reads.counts`) as of `bd07a867e7`. **The sorting is the implementer's, from the census line of each read and not from reading each function through**, and a `°` marks a function that reads only `Circle::frame`. **What these readers should ask the conic is a design question in front of three designers** (`analysis/design-fork/conic-reader-interface`); two of the three already say this family is not one family, so the list is where to look, not the unit's shape.

No construction mints an arc-held circle today, so each of these reads a stored centre and converting them is spelling until one does. **Parked on the four-mints unit**, which is the one to find out whether the STEP import's `recognize_curve` brings an arc-held circle back; if it does, the readers that circle can reach come ahead of that mint.

## The functions (every `°` not placed in another family)

- geom-brep: `curve_face/circle_torus.rs` `axes`°, `meridian`°; `edge_nurbs.rs` `arc_rim_measured`°; `pair_section/gap.rs` `read`°, `critical_gap`°; `pair_section/winds.rs` `azimuth`°, `clear`°; `tangent.rs` `tangent_span_bounds`°; `props/curved.rs` `require_one_chart_branch`°, `cylinder_windings`°, `cylinder_boundary`°, `require_on_cone`°, `cone_boundary`°, `sphere_loop`°, `sphere_boundary`°, `torus_chart_loop`°, `torus_classify`°
- geom-brep: `implicit.rs` `circle_sphere_harmonic` (the circle × sphere zero lane's factored extremes, `(D∓ − r)(D∓ + r)/2r`, read off the stored centre's offset along and across the circle's axis: whether and where a circle meets a sphere)
- geom: `curves/on_carrier.rs` `clearance` (its circle arm: a point's distance from the whole circle, from the stored centre's height and distance along its axis, which the carrier's clear/near decisions read) and `distance_within` (its circle arm: whether a point's foot lies in the arc, and its distance from the arc)
- mesh: `sizing.rs` `sphere_face_widest_cos`° (one designer reads this as a linear height harmonic, so an extent read, not a datum)
- step-import: `adopt.rs` `mapped_self_description`°; `normalize.rs` `mint_band`°, `seam_vertex_on_loop`°, `wall_inversion`°
- sweep: `blend/arms.rs` `chamfer_setback_point`°, `frustum_rim_side`°; `blend/battery.rs` `frustum_arm`°, `curved_arm`°; `blend/reach.rs` `circular_reach`°; `blend/surgery.rs` `arc_past`°, `arc_distance`°, `arc_along`°, `of`°, `arc_within`°; `test_support.rs` `arcs_at`°, `circle_arcs_where`°
- topo: `chart_iso.rs` `traversal_kind`°; `contain.rs` `loop_circle`°; `injective.rs` `on_sphere`° (EMBED's second landing, PR 7679: whether a circle lies on a sphere, its centre's offset along and across the circle's axis); `region.rs` `swept`°, `arc`°, `heading`°; `solid_contain.rs` `wall_crosses_by_turn`°; `surface_group.rs` `coaxial_margins`°; `test_support_fixtures.rs` `arc_cap`°; `validate.rs` `ring_outer_meeting`°, `locus_gap`°
- added by `conic/centre` (PR 9143), each a decision on a circle's stored centre beside a read that `Centre` now takes: `injective.rs` `planes_through`'s sphere through a circle centred on its axis (a separator whose sign is read on the pieces, listed on the circle's zero set unchecked); `offset_axial.rs` `reauthor`'s turn about the centre (`keep_turn`; its `Arc2` centre is `Centre::coordinates`); `ring_path.rs` `path_parity`'s meridian-crest radial and plane (`split_ring_path_crest_radial`, then `plane_roots`); and `sweep` `blend/battery.rs` `frustum_arm` and `curved_arm` above, whose `Meridian` sheet mints the blend surface about the rim's axis (a `Centre::axis_line` caller once separated) and decides the supports' coaxiality on it

- added by the EMBEDGATE rim cylinder: `injective.rs` `rim_cylinder` (the cylinder a plane face's circular rim sweeps about its axis, a separator whose sign is read on both faces and whose zero is read along the rim by value)

`boolean/join.rs` `pt_germ_frame` left this list for `Centre` (PR 9143): a section loop's turning axis, a mint on its closed list.

### Behind an accessor over a held circle (added by `conic/maps`, PR 9139)

The census counts one read at each accessor, not the decisions its
callers make. Two accessors hand out a held circle's stored centre, each
under one `#[expect]`, and these production callers decide on it:

- `topo/src/rim_wedge.rs` `Rim::center`:
  - `rim_wedge.rs` `same_circle` (the `RIM_CIRCLE_CENTER` margin, and the reach it levers at)
  - `rim_wedge.rs` `locus_param` (a point's angle about the rim)
  - `rim_wedge.rs` `reach_as` (the rim's tangent at a point)
  - `rim_wedge.rs` `on_locus` (the rim's axis line)
  - `rim_wedge.rs` `crossings` (the heights and offsets about the centre, four sites)
  - `solid_contain.rs` `sphere_chart_trim` (a rim's height along the sphere's axis)
  - `boolean/reduce.rs` `junction_end_boundary_clear`, `junction_end_held`, `junction_conormal`
  - `boolean/sectors.rs` `junction_bound_side`
  - `boolean/glue.rs` `decided_glue`
- `topo/src/validate.rs` `arc_centre`, the meeting arc's centre:
  - `validate.rs` `segments_meet` (the line arm's foot and `ring_outer_meet_reach`; the arc pair's `circles_of` and `circle_pair`, through which `EdgePair::Apart` is decided)

The same shape without an accessor: a record filled with a held conic's
centre that its readers decide on. These were found by grepping outside
`geom` for `fn …centre/center(&self)` wrappers, and for functions that
take a conic and return a point read off its frame. Those two greps
found only the two accessors above. Of the record kind, found by
reading:

- `boolean/ops.rs` `CutSection::Circle`'s `foot`
- `sweep/src/blend/junction.rs` `rim_trim_circles`'s `(centre, Size)` pairs
- `step-import/src/on_built.rs` `Conic::of`'s `center`

Re-pointed here by `conic/chart-image` (PR 9152), which converted the rest of each function: geom-brep `pcurve_cache.rs` `derive_class_zero`° (the cone arm's rim class: the rim circle's centre on the axis and its height), `torus_oblique_circle`° (the Villarceau gates on the circle's centre); `props/curved.rs` `cone_loop_winding`° (a rim's turn carried to the axis about its centre).

## Decided (Ev, PR 7523, 2026-11-23): `Centre`, a datum no decision reads

The centre is a wrapped value that cannot be added to a vector, stored on a centre-held conic and derived (rounded at the semi-axes' scale) on an arc-held one; asking for it never panics. It has two doors, `axis_line()` and one coordinate door, each gated with a reason per caller, and its callers are a closed list: reporters into a format that is centre-form by its own definition (the STEP writer, a sketch arc written back) and mints of a new entity's datum (a blend surface about a rim's axis, a section loop's turning axis). A classification of the 79 circle readers by an agent told nothing of the designers' positions (39 decide, 22 construct, 12 evaluate) is on `analysis/design-fork/conic-reader-interface` (`circle-reads-classified.md`): the readers that decide go through the polynomial or the point-against-conic readings, not through `Centre`.

- **The STEP writer** states an arc-held ellipse about its derived centre, so the exported curve stands off the kernel's by the centre's rounding. That is the format's limit: it is documented at the writer, not designed around.

## Moved to CONIC (2026-11-23)

Moved from ONEROUND by `git mv` when that track was split on Ev's answer to PR 7523 (`work/conic/log.md`); the id and the body above are unchanged.
