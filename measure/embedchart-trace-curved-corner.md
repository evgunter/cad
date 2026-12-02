# EMBEDCHART trace: a corner of two curves on a curved chart (lane `embedchart-trace-curved-corner`)

MEASUREMENT ONLY, never merges. Row: `work/embedchart/departure-reads-no-curved-corner-off-its-shared-edge.md` (P0).

## Tree and harness

- **Tree**: EMBEDCORNER's `embedcorner/curve-corner` at head `8fd9ded998` (PR 8028; stacks on
  `embedcorner/reach-preamble` `2c713e9227` and EMBED's `embed/stuck-typing`), merged with
  `embedcorner/curve-corner-measure` `8193cbafe` (its `TMP_GATE` census door: every at-rest
  solid asked `clearance::embedded`, depth 40 / 65,536 pairs; each refusal's site, depth and
  `departure`'s exit with both presentations).
- **Added here** (`MEASUREMENT ONLY:` commits on `embedchart/trace-curved-corner`):
  - `beside_curve`'s unread-corner arm writes each unread corner into `departure`'s note:
    surface, periodic axes, and per vertex each wall's carrier, chart image (`iso`, `harm`,
    `wall`, `unread` = no chart image, which on a plane only means none is needed) and
    whether it is on the shared cell (`S`/`o`); for a two-wall corner `one_conic`,
    `continues`, `lies_back` and the cosine of the 3D angle between the two edges leaving
    the vertex;
  - main's pencil cut, ported as `tmp_measure_pencil_cuts` (from remeasure-stuck-b `c83ac5464`);
  - three env-gated **probes** (below), off unless their variable is set.
- **Profile**: dev at `CARGO_PROFILE_DEV_OPT_LEVEL=1` (`sweep` `all` 12.6 min cold; `topo
  --lib` 11 min), runs `--exact --nocapture --test-threads=1`, one test per process, 400 s
  cap. Not checked against hosted CI.
- **Witnesses**: the 66 of `measure/remeasure-stuck-b.md` row 1 (this tree's base is
  stuck-typing), less 13 that are slow at opt 1 or live in `mesh`/`editor-core` (the two
  grazing-plane slow rows, `reach_cone_root_lane`, `a_rod_tipped…`, `a_single_cap…`,
  `an_edge_near_a_node…`, `a_needle_cone…`, the four editor-core partners,
  `reach_probes`), plus the four spiric/torus witnesses of row 2's re-measure: **58 run**
  (`embedchart-trace-curved-corner/tree-classes.tsv`, exits `tree-exits.txt`).

## 1. What curve-corner turns

**No witness of this row turns to `Embedded` on curve-corner.** Classes (SAME = every refused
ask's first exit has a face `Structural` at the unread corner; MOVED = none; MIXED = both):
9 HOLDS (all held on stuck-b too), 21 SAME, 12 MIXED, 16 MOVED.

What it moves: **eleven plane-partner witnesses** (`ring_carry_through_by_piece::{a_lens_ring…,
a_ring_refuses_at_its_least_margin…, a_three_arc_ring…}`, `review_fillet_e2_probes::a_ring_of_arcs…`,
`parallel_cylinder_join::{one_face_walls…, an_island…, the_walls_join…, a_seam_lying…,
rods_across…, equal_wider…, the_rim_crossing_rods…}`) refused on stuck-b with the plane
`Structural` at the unread corner (`S@5139 floor`); here the plane is `Of(Curve(run))` and
they refuse at depth 40 on the **cylinder's `Local`** (`split:unpresented`), the
`present_chart_in` reflex-corner arm the main re-measure already named for the partners. Not
this row's corner. `bisector_lane_stubs::a_slanted_stub…` gains the same plane run in some cells.

## 2. The corners that still refuse (`corner-census.txt`)

Face-sides at the unread corner, summed over refused cells of the 30 corner-bearing
witnesses (cone and NURBS images are unread on this tree — no EMBEDCONE unit, row 2's
NURBS — and set aside):

| shape | face-sides | witnesses |
|---|---:|---|
| **cylinder node, both edges shared**: two different ellipses at 90°, one face each side | 600 | 12: `bisector_nodes` ×7, `verbs_germarms2` ×2, `verbs_germarms2_interval`, `node_probe_rows` ×2 |
| cylinder node, one edge shared, 90° | 436 | same 12 |
| cylinder node, vertex alone, 90° | 118 | same 12 |
| **one conic split in two arcs, both shared, straight angle** (`one_conic` true 91+21+58, false 64+18+46) | ~300 | pencil (cylinder seam × cap), `a_vertex_on_a_grazing_plane::the_boolean…` (plane), `sheets_part…::rims_crossing…`, `a_ruling_across_an_ellipse…`, `node_probe_rows` piece, `reach_cone_split` (plane side) |
| cylinder, one shared, two different ellipses at 15–177° | ~60 | `two_slanted_bottoms…`, `a_slanted_stub…`, `sheets_part…`, `verbs_germarms2_interval` |
| cylinder, vertex alone, straight angle, `one_conic` false | 5 | the tee at `Interval`, `crossing_rods_*` spins ×2 |
| plane, vertex alone, circle + circle 90° | 16 | `parallel_cylinder_join::seams_lying…` |
| plane, vertex alone, line + conic 60–90° (`vertex_corner` gives none; not traced) | ~30 | `a_rim_across…`, `crossing_rods_*` ×2, the two cone-apex rows |
| plane, four walls at one vertex | 22 | `sheets_part…`, `a_ruling_across…` |
| **sphere**: seam circle (`iso`, shared) × off-axis circle (no image), 85–95° | 24 | the lune with its seam off the equator |
| **torus**: two spiric `wall` arcs, one shared, 128° (plane side `Line`+`Spiric`, row 2's) | 383 | `germ_plane_torus_spiric` ×2 |

The census bucket's "corner" is mostly **both edges shared** (600 + ~300): `corner_of`
takes exactly one wall on the shared cell (`injective.rs:5922`, `(true, true)` falls to
`_ => None` at `:5978`), so every such corner is unread on any chart, plane included.

**The node geometry** (equal cylinders, meeting axes): at the node the two cylinders are
tangent, both ellipses cross at 90° in the common tangent plane `T`. Both-shared: the pair is
one wedge of each cylinder **between the same two arcs** — a lens pinched to `V`, the two
faces coincident to first order. Any separator `ψ` zero on both arcs has `∇ψ·d ≤ 0` on the
wedge and `≥ 0` on the other face's same wedge, so its first-order part vanishes on `T`: no
first-order arm can part them. `ψ = f₁ − f₂` (the carriers' difference; `y² − z²` for
`x²+y²=1`, `x²+z²=1`), the product of the two ellipses' planes, does: each factor has one
strict sign on the wedge off its own arc. One-shared at the node: the partner is the
adjacent wedge across one arc `E₁`; the plane of `E₁` parts them at first order (transverse
to both cylinders at `V`). Vertex alone: opposite wedges of one cylinder; a plane through
`V` across the headings parts them.

## 3. Probes (env-gated, on this branch; `probe-*/exits.txt`)

- `TMP_PROBE_PERIODIC`: `reading`'s and `curve_onward`'s periodic gate lifted, the run of the
  next edge chosen by the whole turn that places it on the vertex, that turn carried into
  `past` and the reach (`curve_onward`, ~30 lines).
- `TMP_PROBE_BOTH`: `corner_of` gives a both-shared corner (`read` the lower key).
- `TMP_PROBE_NOPAST`: such a corner's run is read with no `past`, the other edge on its `along`.

| witness (refused asks) | base | periodic | both | periodic+both | +nopast |
|---|---|---|---|---|---|
| `a_ruling_across_an_ellipse…` | 4 R, root both-stuck | same | 4 R at d10–14 | same | **holds (17 E)** |
| `a_vertex_on_a_grazing_plane::the_boolean…` | 32 R, 30 root both-stuck | same | 32 R at d7–11, cylinder still unread | same | corner gone: 22 distance-walk budget, 2 unparted (timed out at 400 s, 109 E/24 R) |
| pencil (f64 16 R, Interval 12 R) | cylinder × cap both-stuck at the seam vertex | same | cap presented, cylinder unread | both runs, **unparted** d40 | same |
| `sheets_part…::rims_crossing…` (18 R) | root both-stuck | same | 9 root, rest d4–6 | d4–6 | d4–6, one-shared `past` corners |
| `two_crossing_bores` / `equal_cylinders` / `seams_off_the_pinch` | 16 / 40 / 12 R, root both-stuck | moved to d1 | unchanged | runs on both, **unparted** d40; both-shared vertex-alone ones still root | same |
| `two_slanted_bottoms…`, `a_slanted_stub…` | 6 / 16 R | deeper (d11–15, distance budget) / cylinder `Of(Curve(run))`, unparted | unchanged | as periodic | — |
| bicylinder (`node_probe_rows`), vertex alone | root | root | root | root | root |

No verdict count changes except `a_ruling_across…`. Where both faces become runs over the
same arcs they end `split:unparted`: `graph_of` refuses two running faces
(`injective.rs:9718`, `(Some(_), Some(_)) => return None`).

## 4. Reading per shape (what certifies, where it belongs)

- **Both edges shared** (any chart): `corner_of` reads the corner; the zero is the run of both
  edges, **wholly on the shared cell** (no `past`); a straight angle of one conic is
  `Reading::Conic`, another `Reading::Curve` via `curve_onward`. An extension of
  curve-corner (`corner_of` + `reading`). Separator: where both faces run over the same two
  edges, `graph_of` must take two running faces, or the conic's plane must be read holding
  both (for one conic it does; the pencil's arcs are one ellipse that `one_conic`, comparing
  tilted frames as one value, does not confirm in 18 of 21 asks).
- **Periodic chart, one shared**: curve-corner's run with the whole turn carried — an
  extension, probed. Necessary, not sufficient: nothing turned.
- **Node one-shared (convex, transverse)**: the curve read alone, continued, with the curved
  other edge decided onto its face side (`leaving` with the other edge's height over the
  continued curve), zero not past, under the shared conic's own plane. An extension of
  `leaving`, not of `curve_onward` (whose run puts the zero on the other ellipse, off that plane).
- **Node both-shared (tangent lens)**: second order at a vertex. The module doc's "second
  order … is not built" (`injective.rs:36`) is written for a wedge-0 *edge*; at a vertex it
  is not typed. A separate reading/arm.
- **Vertex alone, two curves**: `vertex_corner`/`present_vertex_corner`'s quadrant with both
  edges curves (`leaves_line` on each), plane or cylinder — an extension of that reading.
  A straight angle of two arcs `one_conic` cannot confirm (the tee at `Interval`, the spins)
  is not a quadrant; it needs conic-vertex's graph separator without `one_conic`.
- **Sphere, seam × off-axis circle**: no chart of the sphere family reads both (`poses_of`
  `:3836` tries no pose where a shared edge is no coordinate line; `reading`'s chart branch
  `:6169` argues no sphere). Needs an image kind for a non-coaxial circle on the line reading,
  or a chart in which both are conics. Separate.
- **Torus, wall onto the next wall**: `Reading::Wall` takes a straight parallel only
  (`:6147`); a wall image is a graph over `v` by construction, so the run of two walls is one
  graph where both `σ` advance the same way — an extension of `present_wall`, both axes periodic.
