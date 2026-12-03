# EMBEDCHART re-measure on MAIN, lane D: the departure row's four shapes

Row: `work/embedchart/departure-reads-no-curved-corner-off-its-shared-edge.md`,
section "Traced on curve-corner's head, and split (2026-12-02)". Measured after
PRs 8044 (unparted-vertex), 8050 (chart-image), 8053 (torus-wall-corner),
8049 (sphere-corner) and 8052 (node-corner) landed.

## Tree and harness

- **Tree**: `origin/main` `5e8870016` (the tip at dispatch; `ce5f187e1` after it
  is a STATUS render only), merged into `embedchart/trace-curved-corner`
  (`80b1c67f5b`, EMBEDCHART's harness on curve-corner). `injective.rs`
  conflicted in nine hunks, because main's `departure` now returns `Outcome::Split`
  inline. So it was taken from main whole, and the trace's prints were re-applied
  by hand. The probes (`TMP_PROBE_*`) and the ported pencil test were dropped.
- **Prints** (`MEASUREMENT ONLY:` commits `4031d1771`, `0b7351b8d`):
  - `TMP_GATE` asks every finished solid `clearance::embedded` (depth 40,
    65,536 pairs) at both at-rest doors, including `validate_assembled`, which
    the trace lacked. Each answer is printed and never acted on.
  - Each refusal prints its site and depth (`TMPREFUSE`), with `departure`'s
    last note. The note gives both presentations and the shared cell.
  - `cx`/`cy`: every unread corner `beside_curve` types `Structural`, with each
    wall's carrier, its chart image (`iso`, `harm`, `wall`, a row kind such as
    `focalsection`/`projected`, or `unread`), and whether it is shared (`S`/`o`).
    It also gives `one_conic`, `continues`, `lies_back` and the angle's cosine.
  - The both-stuck return is printed `BOTH-STUCK:lens-SecondOrder` where
    `lens` types it `Uncertified{Vertex(V), SecondOrder}`.
  - `lx`/`ly`: the line of the last lazily minted `Unpresented::Local` in each
    face's presentation. This is the last stamp, not necessarily the deciding
    one where a reading falls back.
- **Classes** (`shape.py`): `S1` is two walls, both shared, not a node. `S2` is
  two walls, one shared. `S3` is two walls at a vertex alone. `S4` is a plane
  with 4 or more walls. `NODE-*` is cylinder harm+harm, `one_conic` false, at
  80–100°. `CONE-*` and `NURBS` are corners with a focal or projected image
  (other programs' rows). `pres` means the face is presented.
- **Profile**: dev at `CARGO_PROFILE_DEV_OPT_LEVEL=1`. `sweep --test all` took
  11 min 50 s cold and 2 min 31 s after the stamp commit. `topo --lib` took
  8 min 21 s. Tests run one per process, `--exact --nocapture --test-threads=1`.
  The whole sweep set ran twice, before and after the `Local` stamps, with
  identical counts. Times are in `remeasure-main-D/times.tsv` (2–92 s each).
- **Witnesses**: every test the trace's census (`corner-census.txt`) listed
  under the four shapes, plus the suite pins. That is 17 sweep tests and 2 topo
  tests (`remeasure-main-D/tests.txt`):
  - `seams_lying…_row` is gone from main.
  - the pencil is the suite pin, renamed in 8052 to
    `a_cap_joining_arcs_of_two_ellipses_holds_above_its_cuts_and_refuses_below`.
  - `crossing_rods_build_past_the_ellipse_edge_copy_at_every_spin` was added.

  Counts are of asks; most bodies are asked more than once. Per ask:
  `remeasure-main-D/per-ask-shapes.txt`. Exits: `exits.txt`.

## 1. Both edges shared — SAME

| witness | test | asks | exit |
|---|---|---|---|
| the pencil (suite pin) | pass | f64 24 E / 8 R, Interval 14 E / 6 R (trace: 16 R, 12 R) | all 14 R: both-stuck at d0, cylinder `4v1`/`7v1` × cut cap `8v1` at `5v3`; both faces' corner is two `Ellipse` arcs, both shared, 180°, `one_conic` false (cylinder `harm`, plane unread) |
| `a_vertex_on_a_grazing_plane::the_boolean…` | **FAIL** (`:396`, `ClassificationInvariant`, on main as main-b reported) | 149 E / 32 R | 30 both-stuck at d0: plane two shared ellipse arcs at 180°, `one_conic` true × cylinder **three** walls at the vertex (seam circle `iso` and two `harm` ellipses); 2 unparted at the floor (`Of(Curve)` × `Of(Curve)`) |
| `sheets_part…::rims_crossing…` | pass | 162 E / 18 R (trace 18) | 18 both-stuck at d0: cylinder S1 (`one_conic` true, 180°) × plane S4 |
| `a_ruling_across_an_ellipse…` | pass | 13 E / 4 R (trace 4) | 4 both-stuck at d0: cylinder S1 (`one_conic` true) × plane S4 |
| `reach_cone_split::an_upright_cone…` (plane side) | pass | 492 E / 102 R | 98 both-stuck at d0: cone (`focalsection` arcs, both shared, or `iso` circle + section, one shared) × plane S1; 4 at the floor, cone `Local` (`present_chart_in`'s curved-walls arm) × plane S1 |
| `two_cones_through_one_apex_build…` (6 asks) | pass | — | plane S1 × cone both/one shared, both-stuck at d0 |
| topo `node_probe_rows::a_piece…` | pass | 1 R | **MOVED**: `Uncertified{Vertex(1v1), SecondOrder}`, `lens`'s typed refusal; corners at 90° (node) and 180°, both shared |

**Cause.** This is still the row's own: `corner_of` gives no corner whose two
edges are both shared, on a plane, a cylinder or a cone alike, and the exit is
`departure`'s both-stuck return at depth 0. Since 8052 the pencil refuses half
as often: the bodies above the cut, where the corner is read from the
cylinder's arc, hold. Every body below refuses at the both-shared seam
vertex. The only exit that left this shape is the node piece, now the lens's
SecondOrder refusal (`a-cylinder-nodes-tangent-lens-is-parted-only-at-second-order`).

## 2. Periodic chart, one edge shared / two ellipses 15–177° on a cylinder — PARTIAL (1 HOLDS, 2 MOVED, 0 SAME)

| witness | test | asks | exit |
|---|---|---|---|
| `two_slanted_bottoms_crossing_on_one_wall…` | pass | **31 E / 0 R** (trace 6 R, both-stuck d6) | HOLDS |
| `bisector_lane_stubs::a_slanted_stub…` | pass | 18 E / 4 R (trace 16 R) | MOVED: 4 at the depth floor, `split:unpresented`, cylinder `4v1` × plane `8v5` across arc `15v1` with no vertex in reach, **both `Local`**: the cylinder at `present_chart_in`'s curved-walls arm (`beside_line` gives none), the plane at `present_curved`'s per-axis merge (no graph over either column) |
| `verbs_germarms2_interval::the_meeting_axes_pose…` | pass | Interval 4 E / 2 R (trace 2 R, both-stuck d2) | MOVED: 1 unparted at the floor, plane `Of(Curve(run))` × cylinder `Of(None)` across `5v1`; 1 distance-walk `Budget(Depth)` |

`rims_crossing…`'s one-shared asks of the trace are gone: all 18 of its
refusals are shape 1 × shape 4. **No ask in any witness refuses at a one-shared
corner on a cylinder.** The one-shared corners that remain are on a cone
(`iso` circle or ruling against a `focalsection` arc), in `reach_cone_split` and
the cone-apex rows, which are EMBEDCONE's.

**Cause.** The row's cause no longer describes any exit of this shape. The
slanted stub's cell matches the shape of EMBEDCORNER's dispatched row
`a-cell-a-shared-curve-passes-beyond-its-corner-meets-no-run-in-its-columns`
(plane × cylinder across one arc, no vertex, both `Local` to the floor). That
match is not confirmed at `graph_read`.

## 3. The vertex alone, two curves — SAME (6 of 7; 1 MOVED)

| witness | test | asks | exit |
|---|---|---|---|
| `a_rim_across_a_walls_ellipse…` | pass | 73 E / 11 R (trace 18 R) | 6 at S3, plane `Circle`+`Line`, 90°: 2 both-stuck d4 against the cylinder `Of(Curve(past))`, 4 at the floor against `Of(Point)`; 4 unparted at the floor, cylinder `Of(Curve(past))` × plane `Of(Point)` at a vertex alone; 1 distance budget |
| `crossing_rods_at_rest_spins…` | pass | 29 E / 4 R | 2 both-stuck d5, plane S3 (`Line`+`Circle`, 78°) × cylinder `Of(Curve(past))`; 2 at the floor, cylinder S3 (two `harm` ellipse arcs, 180°, `one_conic` false) × plane `Of(Point)` |
| `crossing_rods_build_past_the_ellipse_edge_copy` | pass | 29 E / 4 R | the same, 2 + 2 |
| `…_at_every_spin` | pass | 85 E / 14 R | 6 both-stuck d5–7 and 4 at the floor, all S3; 4 distance budget |
| the tee at `Interval` | pass | 6 E / 1 R (f64 18 E) | 1 at the floor: cylinder S3 (two `harm` arcs of one ellipse, 180°, `one_conic` false) × plane `Of(Point)`. Unchanged from the trace. |
| `two_cones_through_one_apex_*` (2) | pass | 107 E / 67 R, 2 `Crosses` (as on main-b) | 27 both-stuck d0: plane S3 (`Ellipse`/`Circle`+`Line`, 49–89°) × cone vertex-alone (ruling or circle + `focalsection`). The rest are cone × cone unparted at the floor, and cone one-shared. |
| `parallel_cylinder_join::seams_lying…` | pass | 147 E / 42 R (trace 42) | **MOVED**: the plane's 16 vertex-alone circle+circle asks are gone. The plane is presented `Of(Point)` at `12v1`, unparted at the floor against the cylinder `Of(Through)` (6). The rest are NURBS both-stuck (12) and `Local` floors (24: `present_curved`'s merge, `present_chart_in`'s reflex arm and outside-only arm, `zero_of`'s touched arm). |

**Cause.** Still the row's: `vertex_corner`'s quadrant reads no corner with
both edges curved, nor a straight angle that `one_conic` cannot confirm.
Unparted-vertex (8044) turned seams_lying's plane corners and seven of
`a_rim_across`'s unparted asks. It did not turn the S3 corners: where the
partner is presented the exit is the depth floor, and where it is a past curve
it is the both-stuck return at depth 4–7. The unparted `Curve(past)` × `Point`
asks are `a-vertex-alone-pair-both-read-on-through-the-vertex-refuses`'s
second bullet ("no plane reads a past curve at a vertex alone").

## 4. A plane's four walls at one vertex — SAME

| witness | asks at S4 | exit |
|---|---|---|
| `sheets_part…::rims_crossing…` | 18 | both-stuck d0, against the cylinder's S1 |
| `a_ruling_across_an_ellipse…` | 4 | both-stuck d0, against the cylinder's S1 |

**Cause.** The plane's corner has four walls, two of them the shared ellipse
arcs. Every instance is paired with shape 1 on the cylinder, so it is that
corner's plane side.

## Summary

| shape | status | witnesses | refusing asks at the shape |
|---|---|---|---|
| 1 both shared | SAME | 4 named SAME (+ reach_cone_split and cone-apex plane sides); node piece MOVED to the lens's SecondOrder | 14 + 30 + 18 + 4 (+ 102 + 6) |
| 2 one shared, periodic | PARTIAL | 1 HOLDS, 2 MOVED | 0 |
| 3 vertex alone | SAME | 6 SAME, 1 MOVED (seams_lying) | 6 + 4 + 4 + 10 + 1 + 27 |
| 4 plane four walls | SAME | 2 SAME | 18 + 4 |

Broken: `a_vertex_on_a_grazing_plane::the_boolean…` fails as a test on main
(`:396`), as main-b reported.
