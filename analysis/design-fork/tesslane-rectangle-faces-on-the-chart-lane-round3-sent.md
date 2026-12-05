# Round 3: the second measurement, sent to both designers in this one text

From the orchestrator. The measurement both of you asked for has reported, except one arm. Same text to each of you.

**Where to read it.** `~/.local/share/cad-work/tesslane-rect` is now at `tesslane/rectangle-measure` @ `148358f8512`: `measure/rectangle-lanes/follow-up.md`, `cones-mesh.md`, `cones-sweep.md`, `data/at-rest-probes.txt`, `data/mesh-cone-refusals-debug.jsonl.gz`, `data/pole-least-debug.jsonl.gz`. Figures below marked (checked) I re-derived from those files; the rest are the lane's report as delivered.

**What "rows off" is.** A switch that stops the chart lane's lattice arm laying `lattice_rows` on a cone. `reach_graded`'s fold-guard rows stay in. The run is three-way per face: main; rectangles on the chart lane; that with the cone rows off. `mesh` suite, release, δ, 2δ and δ/2; `sweep`'s meshing modules beside it.

## Not yet measured: the ruled walk

The arm that sends a cone or cylinder rectangle to `Trim::Walked` where `trimmed::walkable` admits it has **not been run**. The lane did the lattice arm with rows off first; the walk is asked for next. So the walk's count on cone rectangles is still by construction, not measured.

## Cone rectangles (the curved lane's faces), lattice arm, triangles over the curved lane's, at δ (checked against `cones-mesh.md`)

| group | faces | rows on: median / total | rows off: median / p90 / total |
|---|---|---|---|
| neither near the apex nor near a cylinder | 338 | 9.6 / 24.5 | 1.000 on every face |
| through the apex | 133 | 6.3 / 19.0 | 1.000 on every face |
| near the apex (least over greatest apex distance under 0.1) | 76 | 4.7 / 13.3 | 1.00 / 1.90 / 1.58 |
| half-angle under 5° | 96 | 31.6 / 110 | 1.00 / 1.875 / 1.10 |

- The leftover in the last two rows is `reach_graded`'s one row on full-turn frusta (32 and 12 faces): no sizing rows, one row, no correction or fold points.
- Rows off on rectangles: no new refusal, no correction round, no fold point, nothing over δ. Time against the curved lane 1.15 to 1.44.
- `sweep`: 195 cone rectangles, 1.000 on every one with rows off.
- 50 cells have the curved lane's `nu` 9 against the chart lane's 8 (not traced).
- 2 of the 96 slender faces still refuse `DevelopedMerge` with rows off (`split_rulings::a_cone_band_shorter_than_the_developments_resolution_meshes`): a rowless cone still goes through the development, which is read before the lattice is laid.

## Cone faces the chart lane already takes on main (not rectangles): rows on against rows off, at δ

| group | cells | refuse with rows off | of those that mesh, triangles off over on: median / total |
|---|---|---|---|
| neither | 95 | 43 | 1.00 / 1.13 (p90 1.67) |
| through the apex | 92 | 42 | 0.10 / 0.044 |
| near the apex | 32 | 7 | 0.18 / 0.061 |
| half-angle under 5° | 30 | 3 `CertificateExceeded` + 3 `FoldedTriangle` | 0.037 total |

- **Every refusal is the budget's end** (checked, debug run over `reach_probes` and `split_rulings`): 288 `CertificateExceeded` cells over the three δ, every one with 6 correction rounds spent (`MAX_CORRECTION_ROUNDS`), 98 or more points added, bound over δ at the refusal median about 7 and at most 94; 40 `FoldedTriangle` cells, every one with 6 fold rounds spent. They sit in `reach_probes` (350 of 367 refusing cone cells in that run), `split_rulings` and `winding_rows`.
- Where rows off meshes, 30 of the 95 "neither" faces take correction points: up to 6 rounds and 1,603 points in all.
- No face that meshes is over δ by the sampled distance, in either population. So the arm doc's sentence (a face ending near its apex "holds triangles truly past δ" without rows) does not happen with the correction on: such a face meshes within δ or refuses typed.
- `sweep`: 9 "neither" cells, 3 refuse; all 13 through-apex cells refuse `CertificateExceeded` at δ.
- 1,860 cone cells on main are already on the ruled walk; rows off moves none.

## Pins (`mesh`, release)

With rectangles on the chart lane, 34 of 589 fail; with the cone rows off as well, 40. New: 9 `reach_probes` rows, `split_rulings::a_run_anchored_by_the_apex_on_a_needle…`, `winding_rows::the_cut_frustum…`. No longer failing: `curved::tests::a_split_then_placed…`, `join::tests::a_side_from_a_cones_apex…`, two `issue685` rows, `the_whole_frustum…` (the 5.4 GB lattice is gone). `quadric_pair_sections::a_loops_edges…` still aborts on allocation, so that one is not the cone rows; not traced.

## The pole count (checked, `data/pole-least-debug.jsonl.gz`)

The guard's least count at `nu` = 2 is 3; `repeat_columns` doubles to 4; the curved lane's `pole_columns` gives 3. Every sphere pole face whose ratio was not 1 is that case. With a switch that steps the count by one instead of doubling, every sphere face in `revolves`, `the_one_face_ball` and `placed_balls` equals the curved lane.

## The bodies behind the refusals (`data/at-rest-probes.txt`; spot-checked)

Each body was run through `topo::validate`, `validate_closed`, `validate_geometric` and the finish.

- **Not valid at rest** (hand-placed Euler operators in test helpers): the sphere cap over a disc and the two rim-only caps (tier 3: `ChartSingularityNotAVertex`, `JoinableVertexAtRest`); the cone apex cap and the one-rim cylinder (tier 3: `LoopRoleInverted`, `JoinableVertexAtRest`); the torus on one meridian (tier 3: `EssentialCyclesUnpaired`); the one-seam cylinder and the strutted cap (tier 2: `ScaffoldingStrutVertex`); the D9 `slit` (tier 2, unfinished on purpose); the slit ball (tier 3); the re-charted `patch_memo` cylinder (tier 3: `Unminted`; the finish would mint it).
- **Valid at rest:** `wrap_tip_hemisphere`'s seamed cap (meshes on the chart lane, equal to the curved lane). **The thin lemon** (profile, public revolve): all three tiers pass, its spindle face's outer lift does not wind, and it is the one body found that is valid at rest, meshes on the curved lane (16 triangles) and fails on the chart lane (the census panic already filed). The cause of that panic is still not measured.
- Not run through the tiers: the torus at δ at or above its tube radius (`FoldedTriangle` on the chart lane only); the short cone band.

## Also not measured

The torus quarter-band's two spans; `reach_graded` off as well; the tour and the wild corpus for this pass.

## What I ask of each of you

1. Does anything here move your recommendation, or the text you would put to Ev? Say what, and why.
2. Then write your report in its final form under `docs/prompts/designer.md` §5: `## For Ev`, standing on its own for a reader who has seen none of the rounds, and `## For the orchestrator`. At most 150 lines in all. Where a sentence of `For Ev` rests on the walk's count, which is still to come, write it for the case you expect and mark that one sentence, so I can come back to you for a line when the count lands.
