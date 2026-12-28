---
id: hand-rolled-rim-scans-outside-the-homed-selectors
kind: issue
title: suites that select a rim by a hand-rolled coordinate scan, outside the six homed selectors
status: open
opened: 2026-11-29
priority: P4
cost: M
---


## The shape

`seed-finder-home-reads-only-the-y-station` decided that a test selects
a rim by the record its builder returns, never by coordinates, and
migrates the six homed selectors (`arcs_at`, `rim_arcs_at`,
`one_edge_rim_at`, `z_rim`, `circle_arcs_at_z`, `circle_arcs_where`).
Its sweep matched those NAMES, so it could not see a suite that rolls
the same scan inline. A second pass over `crates/*/tests` and
`demos/*/tests` for `frame().origin().{y,z}` inside a `filter` /
`find` / `if` guard finds these, each choosing an edge by its circle's
station (and usually its radius) rather than by a record:

- `crates/sweep/tests/ring_carry_through_by_piece.rs` — the scan near
  `:90` (`center.z`, radius, `1e-9`).
- `crates/sweep/tests/self_intersection_proves_injectivity.rs` — two
  scans near `:2725` and `:2796` (`mid(center.z)`, `1e-9`).
- `crates/sweep/tests/pi_seam_and_kiss_through_the_boolean.rs` — near
  `:726` (`center.z − H`).
- `crates/sweep/tests/m5_pr12_refusals.rs` — near `:663`
  (`center.z > 0.5`).
- `crates/sweep/tests/review_fillet_e2_probes.rs` — near `:377`.
- `crates/sweep/tests/a_split_edge_joins_back_on_its_carrier.rs` — near
  `:308` (exact `==` on radius and `center.y`).
- `crates/sweep/tests/review_blend1_r1_probes.rs` — three scans near
  `:57`, `:263`, `:490` (`center.z > 0.5`).
- `crates/sweep/tests/review_closed_chain_junctions_r1_probes.rs` —
  near `:448`.
- `crates/sweep/tests/seam_vertex_sites.rs` — near `:103`.
- `crates/editor-core/tests/edit_bore_two_rims.rs` (`:52`) and
  `edit_bore_chamfer.rs` (`:33`) — a bore's rims by `center.z`.
- `crates/mesh/tests/common/mod.rs` — near `:590` (`center.z == 0.0`).
- `crates/step-import/tests/lamina_annulus_round_trip.rs` — near `:50`.
- `crates/topo/tests/sphere_twin_rows_interval.rs` — near `:234`.
- `crates/sweep/tests/blend_band_reach_rows.rs` —
  `an_open_arc_link_s_reach_is_its_whole_turn`'s `arc_of`: the boss's
  open arcs by `edges_with_corners` at `z = 2`, `ρ = 1` and a `Circle`
  carrier filter. A vertex-point scan, so the frame pattern above
  misses it; found by the blend-suite lane's second pass over
  `edges_with_corners` calls whose result is filtered to circles.

The tipped-shaft scan in `band_annulus_host_boundary.rs`
(`a_tilted_cut_clear_of_a_tipped_cylinder_hosts_trim_carves`, a
`circle.frame().origin()` guard) moved onto the shaft's revolve record
with the blend-suite migration, its placement kept as an
`assert_circle`.

Not this shape (assertions about where an operation put its output,
which the decision keeps): `crates/geom-brep/tests/intersect_table.rs`
near `:3275` and
`crates/topo/tests/the_offset_door_sections_a_cone_with_a_coaxial_sphere_or_torus.rs`
near `:79` read an intersection's crossing set, not a body's rim.

## The fix

Each site moves onto the record its fixture or operation returns
(`sweep::test_support::{RevolvedBody, ExtrudedBody, RealizedBody}` and
their `keyed::` fixtures, `SplitNaming::sections`), with any placement
it still means stated as an `assert_circle` of its own tolerance. The
editor-core and mesh sites reach `sweep::test_support` like the sweep
ones: both dev-depend on sweep with `features = ["test-support"]`
(`crates/editor-core/Cargo.toml:160`, `crates/mesh/Cargo.toml:87`).
The step-import site dev-depends on sweep without that feature
(`crates/step-import/Cargo.toml:60`), so it either turns the feature on
or builds the record from the sweep door's result through
`RevolvedBody::new` once it can see it, or reads `Revolved::rims`
through `CanonicalStructure::canonical_vertex` directly. The topo site
cannot reach sweep at all (sweep depends on topo); its record is the
operation's own, read through `topo::query::{rim_of, edges_between}`.
Where the pass's pattern stops: a scan spelled through
`readback::edge_pose` or a vertex point rather than the circle frame is
not matched, and was not searched for.

## Into the gap: scans through a vertex point

The lane that migrated the remaining suites read every file it touched
for the gap named above, and found these choosing edges by where their
vertices sit rather than by a record:

- `crates/sweep/tests/review_closed_chain_junctions_r2_probes.rs`
  `edges_at_station` — a prism's top rim, both ends at `z`; the record
  is `keyed::prism`'s `cap_edges(0, Cap::Top)`.
- `crates/sweep/tests/lamina_annulus.rs` `edges_where` — the squared
  washer's twelve square edges, by a vertex's distance off the axis;
  the record is the square operand's extrusion read through
  `RealizedBody::b_edge`. `plane_chart_at_y` in the same file picks
  faces by plane origin, which is the face-shaped twin.
- `crates/sweep/tests/closed_chain_junctions.rs`
  `three_top_edges_in_a_row` — three cube edges by vertex `z`; an open
  chain rather than a rim, so it is this row's only if the decision is
  read as covering every selected edge.

- 2026-12-23 — moved from STRUT to FIXTURE by `git mv` when STRUT closed (`docs/doc-ledger/strut-leaves-the-tracker.md`), id and body unchanged.

- 2026-12-24 — P4, from P2: it is duplication in test helpers, with no wrong answer behind it (`work/README.md`, Priority: P4).
