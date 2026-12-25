---
id: a-measured-norm-less-a-stored-radius-is-read-raw-by-identity-readers-outside-the-pcurve-cache
kind: issue
title: A measured norm less a stored radius is read raw by identity readers outside the pcurve cache's distance, so a point built on a cylinder or sphere misses it by √(r²) − r over a box
status: open
opened: 2026-11-15
priority: P2
cost: M
---

Found by the audit of `a-radial-distance-and-a-rulings-azimuth-recover-the-radius-through-a-root`
(`boxfinish/radial-readers`). That unit re-posed `pcurve_cache.rs`'s
`chart_distance` (cylinder and sphere arms) through the rationalized
gap `|R² − w·w| / (R + ‖w‖)` (`radius_gap`, over `norm_gap`). The same
shape, a measured norm less a stored radius on a point BUILT on the
surface and read by a check that needs Zero, stands at the sites
below. Over a box on a radius `r` that a verb stores with no `abs`,
each reads `√(r²) − r`: zero at every `r > 0`, not the zero form.

**Measured** (the first site only): on `boxfinish/doors-read-arcs` at
`95b1e397` with the circle verb storing `r` (its probe `PROBE_R`) and
the unit's two re-posings applied, the tour's cut plate over its study
box passes the hole's extrude and refuses at its first `Subtract`:
`UnfinishedLeaf … VolumeUncomputable { Face 3v1, Escalated { check:
Exact, "props_meridian_on_surface", [0, 3.2e-4] } }`. Raising site:
`crates/geom-brep/src/props/curved.rs` `cylinder_boundary`, its line
arm, `(f0, f1) = (q0.norm() − radius, q1.norm() − radius)`. With that
one site spelled as the signed gap `(q·q − R²)/(‖q‖ + R)` (a local
probe) the premise passes and the same face refuses next at
`props_rim_fit [-6.0e-5, 6.0e-5]`. That is not this shape: the
signed-radius lane traced it (reported to this lane, not re-measured
here) to the closed form's premises being decided on the value
channel at plain `Interval`, where `r_c − radius` is `r − r` by
dependency. It is held by its own row.

**Re-posed by the unit** (`geom_core::radius_gap`, the one home of the
gap): `pcurve_cache.rs` `chart_distance`'s cylinder and sphere arms;
`props/curved.rs` `cylinder_boundary`'s line arm
(`segment_off_cylinder`, the measured site) and `IsoChart::distance`'s
cylinder and sphere arms (`props_carrier_on_surface`, which landed on
main on 2026-11-17 and was found by the re-sweep at the merged base,
not by the probe). The first bullet below is done.

**The sites** (a sweep by pattern, each classed by reading its
function and usually one caller; only the first is measured):

- `geom-brep/src/props/curved.rs`: `cylinder_boundary`
  (`props_meridian_on_surface`, above: done); `sphere_loop`
  (`props_sphere_circle_fit`) and `sphere_boundary` (`props_rim_fit`),
  both `√(‖w‖² + r_c²) − R` for a circle seated on the sphere.
- `geom-brep/src/pcurve_cache.rs`: `torus_oblique_circle`,
  `w_r.norm() − r` (`pcurve_torus_villarceau_offset`).
- `topo/src/contain.rs`: `curved_interior_placement`'s cylinder
  arm (`radial.norm() − radius`) and `sphere_face_containment`
  (`(q − center).norm() − radius`), `bool_curved_contain_carrier`: a
  query point in general, but Zero is its on-carrier branch, which a
  point built on the wall must reach.
- `topo/src/solid_contain.rs`: `sphere_chart_trim`
  (`bool_sphere_iso_rim`).
- `topo/src/rim_wedge.rs`: `on_locus`, `rho − rim.radius`
  inside a root (`seam_cover_on_locus`).
- `topo/src/offset_axial.rs`: `surface_residual`'s cylinder and sphere
  arms (`offset_axial_edge_on_surface`) and `Profile::residual`
  (`offset_axial_concurrence`).
- `topo/src/validate.rs`: `locus_gap`, `rho − *radius` inside a root
  (`ring_outer_locus_gap`).
- `topo/src/link.rs`: `Round::offset`,
  `reach_from_axis(…) − self.radius`.
- `geom-brep/src/curve_face/pose.rs`: `line_wall_read`,
  `wall.distance(mid) − radius`, a line's standoff from a wall at its
  span's middle, whose Zero is the line on the wall (found by the
  re-sweep; its callers not traced).
- `topo/src/torus_region.rs`: `on_edge_plane`'s circle arm,
  which picks a root's own circle by `‖w‖ − radius`.
- `geom/src/curves/on_carrier.rs`: `clearance`'s circle arm,
  `√(h² + (ρ − radius)²)`, read by `Foot::on_carrier`; whether a Zero
  is asked of it there was not traced.

- `topo/src/boolean/reduce.rs`: `junction_end_held` reads
  `(w − axis·h).norm() − rim.radius` into `junction_end_on_rim`, asked
  for a Zero of an edge's end on a junction's rim. The signed-radius
  unit's sweep did not list it; its review found it (2026-11-24).

Not this class (real margins, each a point that is off in general):
`sweep`'s `blend/reach.rs` region functions and `blend/surgery.rs`
distances, `topo`'s `carrier_touch`, `carrier_pair::torus_distance`,
`ring_path`, `injective`, `section_cert`, `geom`'s `cover.rs`,
`geom-brep`'s `locus::clearance` and `pair_section` levels.

**What the sweep could not match:** a radial distance returned by one
function and subtracted in another under a name that is no radius; the
same hazard as a ratio (`radius / ‖w‖`, `stretch`) or as a foot gap
`(q − carrier.eval(t)).norm()`; a cone's radius at a height
(`cone_offset`, which holds a raw `‖w‖` and no stored radius); crates
other than `geom`, `geom-brep`, `topo` and `sweep`.

**The tests that say it is closed.**
- Each site above reads a proven Zero at `Sym<Interval>` over a box on
  the radius for a point built at `centre + r·x`, or is shown to be a
  margin.
- The tour's cut plate, with the verbs storing `r`, no longer refuses
  on a `√(r²) − r` in any spelling.
- The source gate the parent row names
  (`a-verb-stores-a-radius-as-a-magnitude-and-the-symbolic-tier-cannot-use-the-sign-its-gate-decided`,
  unit 3) holds the raw spelling out.

`work/honeone/point-to-carrier-distance-is-spelled-seven-times` is the
same readers seen as one reading spelled many times; one home for the
reading would close both.

**Update (2026-12-23, `boxes/one-chart-window`).** The `sphere_chart_trim`
site (`bool_sphere_iso_rim`) is deleted.

**Update (2026-12-25, `honeone/circle-distance`).** The sites `rim_wedge`'s `on_locus` (now `on_rim`), `validate`'s `locus_gap` (deleted) and `reduce`'s `junction_end_held` read `Curve3::on_carrier`, which decides On by the foot's gap or by `clearance`. A point built at `centre + r·x` reads Zero there over a box on the radius (`a_circle_reads_on_over_a_box_by_whichever_of_its_two_distances_is_shown_zero`, `Sym<Interval>`, ±1e-4 and ±1e-2 on 0.5). A point on the growing circle at angle 0.7 does not: at ±1e-4 both distances leave it undecided, so `clearance`'s circle arm is still this shape
(`work/boxfinish/a-circles-closed-foot-leaves-a-second-order-remainder-in-its-gap-over-a-box`).
