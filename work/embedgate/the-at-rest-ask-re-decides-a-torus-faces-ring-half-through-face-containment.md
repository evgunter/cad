---
id: the-at-rest-ask-re-decides-a-torus-faces-ring-half-through-face-containment
kind: issue
title: The at-rest ask's on-face stations place a point on a torus face through face containment, which decides the ring's half again inside the boolean
status: closed
opened: 2026-12-15
priority: P2
cost: M
closed: 2026-12-15
---


## Finding

`bool3_torus_doors::a_boolean_on_a_torus_decides_no_ring`
(`crates/sweep/tests/bool3_torus_doors.rs:771-779`) watches the margin
`R − r` of a turned donut's torus. Inside the boolean, only
`on_surface_circle_frame` may classify it. On `embedgate/gate`
`2cbeae2f3a` the subtract of "a brick through the donut's tube" classifies
it again, in hits main does not make: `curve_face_pose_belly_graze` 222,
`bool_torus_frame_radius` 42, `chart_point_on_axis` 42 and
`curve_face_pose_plane_parallel` 28. The same row is green on main
`adb627477f`.

A backtrace taken at the first `bool_torus_frame_radius` hit (a
probe-only print in `geom_core::k_stats::margin_watch::note`, reverted)
reads the chain
`boolean_op_with` → `AtRestBody::embedded` → `clearance::embedded_asking`
→ a pair's `on_face_stations` → `LocalMemo::station`
(`crates/topo/src/clearance.rs:4120`) → `station_region` →
`contain::place` → `torus_face_containment`
(`crates/topo/src/contain.rs:1359`) → the torus region's `contains` →
`decide_positive("bool_torus_frame_radius")`
(`crates/topo/src/torus_region.rs:1129`).

The body builds and is valid. Nothing is refused. The fault is the
one-decision discipline the row pins: the gate's point placement on a
torus face classifies the ring's half afresh, where the ring was decided
once at the face's frame. Only the first `bool_torus_frame_radius` hit
was traced; that the other three predicates' hits come from the same ask
is read from main making none, not traced.

## Asked first

Whether the station's containment should read the ring's stored
decision, or the row's named list should admit the gate's placement as
one reader. The row is red until one of the two.

## Resolution (2026-12-15)

Traced at the first watched hit of each predicate on `d927946e3e`, in
CI's closure config. All four extra predicates are one door,
`TorusFaceRegion::contains`. The at-rest ask asks it at a station on the
torus's inner equator (`v = π`, the middle of a first cell spanning the
whole minor period), where a point's axis distance is `R − r` bit for
bit. It gets there through `cell_region::station_region` and
`cell_region_lifted`, by way of `contain::torus_face_containment`.

- **The axis guard and the chart read-back** (`bool_torus_frame_radius`,
  `chart_point_on_axis`) re-decided the ring. Both now take the ring's
  decision. A station of a ring torus's own chart is placed at its own
  coordinates (`TorusFaceRegion::contains_at_chart`, reached through
  `contain::station_placement`). It is off the axis by the held
  `geom::RingTorus` (`R > r`, so `ρ = R + r·cos v ≥ R − r > 0`), and its
  foot is its own `(u, v)` (`QueryFoot::of_chart`). A spindle sheet, and
  every arbitrary-point caller of `contains`, still asks the axis.
- **The station is one argument.** `contain::Station::of` steps the
  place to the scalar once (`contain::station_step`, a place step
  registered in `scripts/gates/from-computed-sites.sh`) and evaluates the
  face's stored surface at those coordinates. The door takes a point or
  a station (`contain::Asked`), so the coordinates never reach it apart
  from the point they evaluate. At `Sym`, where `from_computed` mints an
  opaque unknown per call, the coordinates and the point are functions
  of the same unknowns.
- **The region walk's two pose readings** (`curve_face_pose_belly_graze`,
  `curve_face_pose_plane_parallel`) are the walk's legs from a station
  on the inner equator, read against an edge's plane. Each was traced to
  its edge. The leg is a parallel of radius `R − r`. The belly
  (`R − r − |d₀|`) is read against the profile meridians' planes,
  `EdgeKey(1v1)` and `EdgeKey(2v1)`, which hold the axis, so `d₀` rounds
  away. The swing (`(R − r)·|sin θ|`) is read against the brick side's
  spiric planes, `EdgeKey(13v1)` and `EdgeKey(18v1)`, which are parallel
  to the axis, so the sine is one. Tier 3 alone reads neither, only
  `on_surface_circle_frame`, a leg's own frame. They stand, named for
  the boolean's walk alone, for two reasons. The ring entails `ρ > 0`,
  not `ρ > |d₀|` or `ρ·|sin θ| > 0`. And in band each sets one path
  aside as a graze, and the walk reads another; neither refuses the
  query. `bool3_torus_doors::a_boolean_on_a_torus_decides_no_ring`
  pins each run's count per predicate exactly, (the boolean, tier 3):
  `on_surface_circle_frame` (127, 2), `curve_face_pose_belly_graze`
  (113, 0) and `curve_face_pose_plane_parallel` (15, 0). That holds
  through the tube; the clear brick reads none. A ring-cited form of the
  three, which no record yet supports, is
  `work/embedgate/a-parallel-legs-readings-against-an-edges-plane-cite-no-ring.md`.

The pins, in `crates/topo/src/torus_region.rs`'s tests:
- `a_ring_torus_station_is_off_its_axis_by_the_ring`: no frame-radius
  or chart-point verdict at a ring station, and the same answer as at
  the point.
- `a_spindle_sheets_station_still_asks_its_axis`.
- `a_stations_chart_foot_is_the_points_own_foot`: equal to 1e-12, the
  coordinates modulo a turn.
- `cell_region::tests::a_station_reaches_the_door_at_its_own_coordinates`:
  a tilted torus patch's stations, a turn past the principal window,
  answer as their points do and as the patch says, at stations whose
  swapped coordinates answer otherwise.

The mutants:
- Skipping the guard for every torus kind reds the spindle row.
- Placing the station at its point again reds `bool3_torus_doors` on
  both `bool_torus_frame_radius` and `chart_point_on_axis`.

The hit counts in "a brick through the donut's tube", at the boolean:

| predicate | before | after |
|---|---|---|
| `bool_torus_frame_radius` | 21 | 0 |
| `chart_point_on_axis` | 21 | 0 |
| `curve_face_pose_belly_graze` | 111 | 113 |
| `curve_face_pose_plane_parallel` | 14 | 15 |
| `on_surface_circle_frame` | 127 | 127 |

The `+2` belly and `+1` swing readings were traced station by station,
before (`9cc11090d2`) against after, on the same 347 region queries.
Four differ, and the rest read alike:
- Three stations whose `u` reads a turn apart: the chart inversion's
  principal `−π/4` against the station's `7π/4`, and `−0.2945` against
  `5.9887`. These give −1, +1 and +1 belly readings. The same point,
  named a turn apart, aims and orders the walk's paths differently.
- One station at `v = π` whose coordinates are bitwise the same, and
  whose point differs in the last digit of `z`: `foot(p)` in closed form
  against `eval(uv)`. It gives +1 belly and +1 swing. One of its paths
  settles differently.

One verdict can move from a refusal to an answer. Where `R − r` lies in
the query band's zero, the axis guard decided it at that band and
refused `Escalated`. The station now takes the mint's decision.
`geom/src/surfaces/ring.rs`'s contract: "A reader of a `Surface::Torus`
… holds the ring by holding the carrier and decides nothing further
about it."

