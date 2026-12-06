near-pole-circle: the PR body for #8331 (part 2 of the report). Title: "tesslane: a circle near a sphere's chart pole meshes; the chord schedule is graded along the edge"

---
Closes `work/tesslane/a-tilted-circle-near-a-sphere-pole-refuses-at-the-sphere-arm.md`. The folds left beside a pole at 1e-7 move to a new row, `work/tesslane/the-sphere-arm-triangulates-in-one-affine-image-of-its-chart.md` (below).

## The problem
The trimmed lane's sphere arm chords each boundary edge so that every chord's image on the chart spans at most one lattice step. It used to read one speed bound for the whole edge and chord the edge uniformly at that speed. A circle passing `d` from a sphere's chart pole moves at about `1/d` in azimuth there, and only there. So the uniform count grew as `1/d`: at 1e-3, 22,640 points on one edge. Past a per-edge budget the face refused `SphereTrimShape { ChordBudget }`. A user cannot see where a chart's pole is, so a part crossing near one stopped drawing for no reason they could act on.

## What changed
**The rim-chord rule is stated per chord** (`crates/mesh/README.md` `[mesh.sizing]`, the rim-chord bullet):
- before: "on each chart axis, a boundary's chord count is at least its image's speed along that axis times the parameter span, over the face's lattice step on that axis."
- after: "each boundary chord's image, on each face of the edge that reads a lattice, spans at most one lattice step on each chart axis, certified per piece of the edge from the image's speed bound over that piece. The pieces are a dyadic partition of the edge, each at its own count and never more chords in all than the whole edge at one count (`schedule.rs`), so a boundary is chorded finely only where its image is fast."

The lattice theorem's premise ("a boundary chord spans at most one lattice step") is untouched. The count sentence described the uniform schedule's code and is re-worded with this code (ruling, 2026-12-05). `git log -S` on the old sentence finds it was written by `b17f584ba57`, which introduced the uniform count. Main's merge re-worded the bullet's first half, and that is kept as main wrote it.

**The schedule** (`chords::Schedule`, `crates/mesh/src/schedule.rs`):
- **What a piece asks.** A piece `[a, b]` asks the largest of:
  - each lattice-reading side's `⌈s_u·ℓ/h_u⌉` and `⌈s_v·ℓ/h_v⌉`, with `(s_u, s_v)` that side's speed bound over that piece alone;
  - the carrier's share `⌈ℓ·n/Δt⌉`;
  - one chord.
- **The roots** are the whole span, or the sub-arcs between crease joints (`t₀ + Δt·sub_arc_joint(k, m)`, `sweep::skin`'s knot expression).
  - The whole span asks the carrier's `n` itself, and each side's ask at its whole-span speeds.
  - The root is known by where it is asked, not by comparing floats.
- **The search.**
  - It is one frontier over every root's pieces. It cuts the piece of greatest count next (ties in creation order) and asks both halves before cutting.
  - A half asks at most half its piece's count, rounded up.
  - A piece is a leaf where it asks at most `max(2, ⌈floor⌉)`. The floor is a lower bound on any partition's total: chart displacement for an image whose bound reads the span, `s·ℓ/h` otherwise, and the carrier's share.
  - A cut is kept only if the halves' best partitions ask strictly fewer. The tree settles bottom-up.
- **What the schedule is.** A dyadic partition of each root, each piece chorded uniformly at its own count, never more chords than the roots' own counts.
  - Where the search finishes inside its budget, it is the least such partition under the pieces' asks as the search reads them.
  - Where it does not, no uncut piece asks more than the last piece cut.
  - An edge no cut helps is one piece at `t₀ + Δt·i/n`.
- **Work.** `schedule::MAX_PIECE_ASKS` = 2¹² asks per edge, roots counted.
  - Past the cap, every uncut piece keeps its own count: sound, and no finer than the roots.
  - The tilted pair at d 1e-6, δ 1e-4 reaches the cap (4,095 asks; a finished search asks 4,141) and leaves the finished schedule. At d 1e-5 the search finishes at 3,471.
- **Counts as counts.** A side's step that is NaN, `−0.0` or negative refuses `StepNotPositive` where it is read, and a NaN speed refuses `ResolutionOverflow`. The total is read against `sizing::MAX_COUNT` by `sizing::capped_count`.
- **Order.** The sides are read as a set.

**Retired.**
- `trimmed::MAX_SPHERE_EDGE_CHORDS`, `AnalyticRow::chord_budget`, and the public `SphereTrimCause::ChordBudget`. Their readers outside `mesh`:
  - the Python note, through `name()`;
  - tracker rows `the-sphere-trim-shape-refusal…` and `a-needle-cone-through-its-apex…`, updated;
  - the closed row and DUAL-REVIEW-LOG, history, left as they are;
  - the demos' "chord budget", which means δ.
- `ThroughPole` stays.
- A coarser δ still never refuses where a finer one meshes: a piece's count is monotone in `h`, and so is the search's.

**The fold budget** (`trimmed::MAX_FOLD_ROUNDS`, 6 → 32). **This is a cover, not the cure.**
- Beside a sphere's pole, a triangle well-shaped in the CDT's plane stands edge-on on the sphere. The arm triangulates in one affine image of its chart (`u` scaled by `1/cos v` at the polygon's middle latitude). The cure is a plane right at both poles, filed as its own row (P2, H) with three prototype planes measured and why each fails.
- A fold round splits the folded triangle at its centroid. With the budget lifted:
  - at 1e-3 and 1e-5 the splits converge on one limit point, the swing halving about every two rounds. Every cell meshes, the longest in 12 rounds (11 at 1e-5);
  - at 1e-7 they multiply the folds (to 307 by round 32) and never converge.
- The budget is 12 × 2, rounded up to a power of two.
- A face that refuses while a fold is being cured refuses as the fold (`FoldedTriangle`). The later rebuild's own refusal (`UnresolvedWinding`, a triangle inside the rounding of its corners) is the splits' debris.
- Cost, measured before main's merge, over `mesh` whole and `sweep`'s 72 meshing modules:
  - 31 faces enter the fold cure;
  - only the six 1e-7 faces of `spheres_crossing_off_every_edge` reach 6 rounds;
  - at 32 they refuse in 0.03–0.62 s, against 0.04–0.08 s at 6;
  - no pinned fold meshes.

**geom-brep.**
- `Pcurve::speed_reader` / `SpeedReader::bound` is bit for bit `speed_bound`, with a projected net's span table (`NetSpans`) read once per side instead of once per piece. That per-piece rebuild was the 10–20 ms behind the first graded build's 2–35 s net cells.
- `work/tesslane/a-nets-speed-table-is-rebuilt-on-every-ask.md` notes what is left: once per half-edge per tessellation.

## Measured (release)
**On PR 8033's head, before main's merge** (uniform → graded). Main's merge changed the lattice steps (PR 7615), and these poses were not re-timed on this head:
| pose | uniform | graded |
|---|---|---|
| tilted pair, d 1e-3, δ 1e-2 | 22,640 pts, 0.12 s | 293 pts, 8 ms |
| tilted pair, d 3e-4 … 1e-5, δ 1e-1 … 1e-3 | `ChordBudget`, or up to 6.7 s | meshes ≤ 0.15 s |
| r 1e-3 ball on the sphere | 16,001 pts, 2–3 s | 97 pts |
| rod by the pole, gap 1e-6, δ 2e-4 | 17,967 pts, 29 s (A∖B 178 s) | 1,095 pts, 0.3 s |
| cone ∪ ball, circle d from the apex, d 1e-2 … 1e-5 | — | 29–40 pts at δ 2e-2, flat in d |

**The yardstick** (`near_a_pole_the_count_grows_as_the_log_of_the_distance`): +92 to +96 chords a decade of `d`, against the argued bound of 159. Uniform multiplies by ten a decade. The row holds the bound on this head.

**On this head** (main merged at `ef8ec2442a`):
- The tilted pair at δ 1e-4: 2,804 chords at d 1e-5 (3,471 asks, finishing by itself); 3,330 at d 1e-6 (cap reached, the finished schedule). The whole span asks 10⁷–10⁸.
- The circle beside the pole, 72 cells: 63 mesh and 9 fold (1e-7 at δ 5e-2, 2e-2, 5e-3).
- Over `mesh` whole and `sweep`'s 72 meshing modules: 144,226 edges scheduled, 213,838 asks (at most 3,471 for one edge), 21.3M chords.

## What still refuses (this head, δ 2e-1 … 2e-4)
- `FoldedTriangle`: the circle 1e-7 from the pole at δ 5e-2, 2e-2, 5e-3, under each union and `a ∖ b` (nine cells), and the trimmed face's at δ 5e-3. All pinned, all on the new row.
- `ThroughPole`: a circle through the pole (d 1e-8).
- The tilted pair at d 1e-7: the union refuses (LATHE's row).
- At ε 1e-6 and 1e-12: the fixtures below.
- At ε 1e-12: one cell of `spline_section_trims`' rod by the pole (below).
- On PR 8033's head, the 1e-7 cells at δ 1e-1, 7e-2, 1e-3 and 2e-4 folded too; with main merged they mesh.

## The ε rows
Where a boolean does not answer at an ε row, the row passes over that pose, says so, and is pinned to the refusal (red once the pose builds):
- the tilted pair at d 1e-6, ε 1e-6: `bool_vertex_face_side`, 1.4e-6 inside the band;
- d 1e-4 unspun, ε 1e-12: `pcurve_azimuth_period` 1.25e-12 from a full turn. Added to `work/pcert/azimuth-period-gate-escalates-between-two-pass-readings.md`, which had no pose;
- the cone's apex at ε 1e-6: the union refuses `GermSectionUnbuilt (TubeStraddles)` at d 1e-2, 1e-3, 1e-4. Added to `work/ssiarith/a-ball-beside-a-cone-apex-misses-a-march-component.md`;
- the rod a millionth short at ε 1e-6: inside the band, `bool_vertex_face_side`.
The side-order row now runs at d 1e-5, which builds at every ε.

**Legs**, `--no-fail-fast`:
- **ε 1e-6:** `mesh` whole 614/614 (slow set in). The touched `sweep` files 30/30.
- **ε 1e-12, from a clean tree:** `mesh` whole (rows lost to memory re-run at two jobs).
  - Four rows fail the same way on main alone: `perf1_torus_sizing::torus_sizing_sweep…`, the two `d9_mesh_goldens` rows, and `sweep`'s `spheres_crossing_off_every_edge::the_plain_witness_builds_its_seam_crossing_at_the_interval_scalar`.
  - One cell fails that main meshes: `spline_section_trims::a_thin_rod_by_a_balls_pole_meshes`, A ∖ B at δ 2e-2. The graded schedule puts two section chord points opposite each other across the pole axis. The cap joins them, and PR 7573's join splits that side at the foot of its midpoint, which is the pole, leaving a second vertex 4.8e-16 from the pole vertex. Filed: `work/tesslane/the-join-splits-a-side-through-a-pole-at-the-pole-vertex.md` (P2). That cell is pinned at ε 1e-12 and stood down, saying so.
  - The touched `sweep` files: 29/30, and the one red is main's.

## Rows
- `schedule`:
  - the plateau; a flat profile at one ask; the switch (one under is cut, a tie is not);
  - the near-pole phase;
  - the exhausted budget (no piece larger than the last cut; spent, not overspent);
  - a half at most half its piece;
  - a later sub-arc cut though an earlier one could spend the budget.
- `chords`:
  - each sub-arc between crease joints at its own count (the carrier's share held where it asks more), every joint a chord point;
  - a step that is not a length refuses;
  - a side's count is `⌈s·ℓ/h⌉`;
  - the side order, bit for bit;
  - **every chord's image sampled at 25 points within a step**, on a circle whose approach is off its edge's middle;
  - the log yardstick and the cone's apex, each with that dense premise;
  - the sixteen spins;
  - the fine δ;
  - the carrier's share (`(0, 2π)` at `n = 13` is 13, and every `n` to 2,000);
  - `MAX_COUNT` on the total.
- `sweep`:
  - the circle beside the pole across the δ sweep (closed, wound outward, the volume within the chordal deficit);
  - `a_circle_beside_a_pole_builds_and_draws_but_folds_nearest_the_pole`, renamed from `…_though_the_mesher_refuses_it`.
- `mesh::spline_section_trims`: the rod a millionth short meshes at δ 1e-1 and 5e-2.
- Removed: the test copy of the old settling rule (`settled`), and the row that exercised only it.

**Mutants** on the fix-pass head:
- the schedule mutants against `mesh`'s chords/schedule/sizing/trimmed lib rows and `route_rows` (104 rows, green unmutated);
- the fold mutants against `sweep`'s three beside-a-pole rows and the rod row.
| mutant | red |
|---|---|
| a tie cuts | 5 |
| never cut | 11 |
| the whole span's bound on every piece | 6 |
| the budget read off by one | 2. **Green before this pass**; held now by "not overspent" |
| a crease joint one ulp off | 1 |
| the bound over half the piece | 8 |
| the bound over the mirrored piece | 3 (**the dense premise row**, the cone with its premise, 1 route row) |
| the carrier's share dropped on pieces | 1. **Green before this pass**; held now by a carrier asking more than any side |
| prune at four times the floor | 4 |
| the cap at 2⁶ | 4 |
| the first side only | 9 |
| prune at the floor unrounded | 0. Equivalent in output: a piece asking `⌈floor⌉` cannot be beaten, so the extra cuts are never kept; it costs asks only |
| no half clamp | 1 |
| cuts in creation order | 3 |
| a NaN speed sizes nothing | 1 |
| a sign-set step not refused | 1 |
| the root reads its sides piecewise | 0. Equivalent: the same bound, bit for bit |
| a refusal mid-cure is not the fold's | 3 |
| the fold budget back at 6 | 2 |

## What moves
- `sweep`:
  - `tilted_sphere_pair::a_section_passing_near_a_pole_or_through_it_builds`: 1e-4 and 1e-5 mesh.
  - `spheres_crossing_off_every_edge`: 1e-5 draws ×6, and 1e-7 is Folds ×3 + Draws ×3. `Want::Budget` is gone.
- `mesh` `route_rows`, re-pinned on main's merge: the four `x0 = 0.3` sliced-ball cells and the K stream's "ball less a slab turned 0.3" (153 vertices, 302 triangles) and "at 0.3 turned 2e-9" (102, 200). The `x0 = 0.6` cells hold.
- **Renders.** `demos/renders/sheave.png` and both montages moved on this PR's first head. On that head a whole circle whose `2π·n/2π` rounds above `n` got one chord too many: the sheave's radius-1.6 circles asked 13 at δ 5e-2 and got 14. The band that moved is the cylinder wall between the rim's back and the web.
  - This head chords them at 13 again. The render lanes ran on this push (run 47614673529, green) and re-baselined `sheave.png` alone (`a470bcac6c`), byte for byte back to the frame before this PR (md5 `f1806767…`).
  - The montages are main's, taken in the merge, and did not move.
- **Slow set** (exact names): the δ-sweep row (17 s) and the rod a millionth short (8–10 s; 88 s at ε 1e-12). The fine-δ row is renamed in the list.

## Suites
- `mesh` whole, ε 1e-9, slow set in: 614/614.
- `sweep`'s 72 meshing modules: 688/693. The five that fail (`a_closed_conic_in_the_partners_face::a_hole_sharing_the_rim…`, `wedge_end_doors::a_plane_tangent_to_a_hole…`, two `bisector_nodes` rows, `band_planar_oblique_fillet::a_brick_through_a_steep_elliptic_end…`) fail identically on main alone at `ef8ec2442a` (687/692).
- Clippy `-p mesh -p geom-brep -p sweep --all-features --all-targets -D warnings`, `scripts/run-gates.sh`, `work.py lint` and the slow-set name check all pass.
- New default-ε rows run alone in 0.03–0.33 s.
- Main merged again before the push (`23b86d3d7f`, a montage conflict only): `mesh` whole 614/614, `sweep`'s touched files 30/30, `geom-brep`'s speed rows 46/46. Everything else here was measured with main at `ef8ec2442a`.
- Hosted, on `45808492b7`: CI run 47614536668 green, including `test (kernel)` and `test (app)` with their ε 1e-6/1e-12 and slow-set steps. The render run 47614673529 is green.

## What was not run
- The demo roots: no public signature moved in this pass; `ChordBudget`'s removal was checked against both roots on the first head.
- `sweep` whole: only its meshing modules and the touched files.
- The first block of the measured table, on this head.
- A crease-joint body (below).

## The crease joints
No body reaches an arc rim of several sub-arcs on a lattice-reading face, in the suites or by hand. The loft is the one minter of such a row, and it cuts its wall at every joint (`sweep`'s `a_rim_covering_part_of_its_row_re_mints_the_rows_arc`). Building one by hand would need a face minted on the loft's uncut creased surface (`sweep::test_support::lofted_cylinder_walls`) through `topo::construction`, which was not done in the hour allowed. So the bitwise joint claim is held on flat sides and by reading: a joint is a root's end, and every cut is pushed as computed.

## Filed or added to
- New: `work/tesslane/the-sphere-arm-triangulates-in-one-affine-image-of-its-chart.md` (P2, H).
- New: `work/tesslane/the-join-splits-a-side-through-a-pole-at-the-pole-vertex.md` (P2, M).
- `work/inside/point-in-solid-refuses-a-ruled-face-a-spline-bounds.md`: the cone less a ball beside its apex refuses `PartialConeFace` at d ≤ 3e-3 (the review's "cone ∖ ball does not build").
- `work/pcert/azimuth-period-gate-escalates-between-two-pass-readings.md`: the ε 1e-12 pose.
- `work/ssiarith/a-ball-beside-a-cone-apex-misses-a-march-component.md`: the ε 1e-6 refusals.
- `work/tesslane/a-nets-speed-table-is-rebuilt-on-every-ask.md`: what the reader cures and what it leaves.
- The review's "tilted pair at radius 1e3 does not build" is the operand, not the boolean: a ball of radius 1e3 is outside the session box (`OutsideSessionBox`). Nothing is filed.
- Earlier on this PR: `work/tesslane/a-projected-circles-azimuth-bound-is-loose-away-from-its-pole-approach.md` (P2), and the SSIARITH cone row.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01BJC3B4T9DZqioYSiCAE9GA
