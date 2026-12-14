Item 3 (floors run-wide; the "floor of 20"). Probe e6d48d4d41, on the probe branch only.

What raised the two full-circle rims to 20 (survives_near_axis_vertex_arc_endpoint, edges 3v1 and 4v1): `chords::tighten`, through `rule_sides` → `FaceLattice::speeds`. Neither floor did it. I logged each stage of compute_chords:
- carrier_count gives 8;
- tighten gives 20;
- short_loop_floors and coincident_end_floors do not touch these edges.

The 20 is the lattice step of the far face, face 4v1, over the rim's 2π. Face 4v1 is a `Surface::Spindle`. The arm's `kind()` maps Spindle to "other" and skips it, so the arm saw only the cylinder 3v1 (n 8). So yes: it is a step ask the arm did not read, not a floor.

With Spindle admitted as a kind (LANE_DIV2_SPINDLE):
- the run is 3v1 plus 4v1, and n = 20, set by the spindle's lattice;
- neither rim is short; each keeps 20 chords and gains no points;
- the body's faces go from 48/480 triangles (floor-kept, 24 per rim) to 40/400, which is main's count exactly.

On the ci set those two were the only floor-short rims. So once the arm reads the spindle, the ci set has none.

Floors run-wide (LANE_DIV2_FLOORRUN: a floor's points go to every face of the run, so every rim of the run takes them through the faces' columns): built. On ci it has nothing to act on.

ci (mesh, profile ci), run-wide, removal off, SPINDLE plus FLOORRUN, against the earlier run-wide log:
- the same 6 reds;
- 1515 face rows, and only that body's two faces differ (as above);
- no outcome or rounds change;
- totals: rims 2225 → 2227, faces 1230 → 1231, runs 1085, laid_once 21 (no change), end_served 103, cols_merged 62, route_disagree 0, nonaffine 0;
- four ci tests hold a Spindle face. Only this body's has a rim; the lemon and one-face spindle faces have no rims and do not change.

Cell A (r 0.05; c 0.9238 and c 0.8798; δ 1e9 and 1): the bytes hash the same with and without the two switches (60b6aab1857be47e, 94752fa71a025ae1). There are no floors on the torus cells.

So the arm needs Spindle in its kinds, which is a gap in the probe and not a design point. With it, "floor" never fires on ci. A floor case for the floors run-wide rule would have to be built.

Next: item 4 (the five tolerances on the one-rim cells, the two-rim cells and cell A, and the two-rim cells that fold without end lines). I am running with SPINDLE on from now; it does not touch the torus cells.
