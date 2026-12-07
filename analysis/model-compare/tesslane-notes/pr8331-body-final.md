Closes `work/tesslane/a-tilted-circle-near-a-sphere-pole-refuses-at-the-sphere-arm.md` and `work/tesslane/the-join-splits-a-side-through-a-pole-at-the-pole-vertex.md`. The folds left beside a pole at 1e-7 are `work/tesslane/the-sphere-arm-triangulates-in-one-affine-image-of-its-chart.md`.

## The problem
The trimmed lane's sphere arm chords each boundary edge so that every chord's image on the chart spans at most one lattice step. It read one speed bound for the whole edge and chorded the edge uniformly at that speed. A circle passing `d` from a sphere's chart pole moves at about `1/d` in azimuth there, and only there, so the uniform count grew as `1/d` (22,640 points on one edge at 1e-3), and past a per-edge budget the face refused `SphereTrimShape { ChordBudget }`. A user cannot see where a chart's pole is, so a part crossing near one stopped drawing for no reason they could act on.

## What changed
**The rim-chord rule is stated per chord** (`crates/mesh/README.md` `[mesh.sizing]`, the rim-chord bullet): each boundary chord's image, on each face of the edge that reads a lattice, spans at most one lattice step on each chart axis, certified per piece of the edge from the image's speed bound over that piece. The pieces are a dyadic partition of the edge, each at its own count and never more chords in all than its roots at one count each: the whole edge, or each sub-arc between its crease joints, whose carrier share is `n/m` of the edge's `n`. The lattice theorem's premise ("a boundary chord spans at most one lattice step") is untouched. The count sentence it replaces described the uniform schedule's code (written by `b17f584ba57`, which introduced the uniform count) and is re-worded with this code (ruling, 2026-12-05).

**The schedule** (`chords::Schedule`, `crates/mesh/src/schedule.rs`):
- **A piece's ask.** A piece `[a, b]` asks the largest of each lattice-reading side's `⌈s_u·ℓ/h_u⌉` and `⌈s_v·ℓ/h_v⌉` (that side's speed bound over that piece alone), the carrier's share, and one chord. The carrier's own count is `chords::carrier_count`, one home for the chord pass and the rows.
- **The roots** are the whole span, whose share is `n` itself, or the `m` sub-arcs between crease joints (`t₀ + Δt·sub_arc_joint(k, m).get()`, the same `Share` read main's chord pass makes), each of share `n/m` exactly. A share read through the span (`(b − a)·n/Δt`) rounds above it and its ceiling takes a whole chord: `(0, 2π)` at `n = 26`, `m = 2` asked 28.
- **The search** is one frontier over every root's pieces. It cuts the open piece of greatest count next (ties in creation order), asking both halves first. A half asks at most half its piece's count, rounded up; a half whose bound does not read (`∞`) takes half its piece's, and a root that does not read is a leaf. A piece is a leaf where it asks at most `max(2, ⌈floor⌉)`, the floor being a lower bound on any partition's total. A cut is kept only where the halves' best partitions ask strictly fewer, so a plateau does not stop it; the tree settles bottom-up.
- **What it is.** Inside its budget, the least dyadic partition under the pieces' asks as the search reads them; past it, no uncut piece asks more than the last piece cut. `schedule::MAX_PIECE_ASKS` = 2¹² asks per edge, roots counted. Nothing in the schedule bounds an edge's chords; `sizing::MAX_COUNT` caps the total (`ResolutionOverflow`).
- **Counts as counts.** A side's step that is NaN, `−0.0` or negative refuses `StepNotPositive`; a NaN speed refuses `ResolutionOverflow`. The sides are read as a set.

**Retired.** `trimmed::MAX_SPHERE_EDGE_CHORDS`, `AnalyticRow::chord_budget` and the public `SphereTrimCause::ChordBudget`. `ThroughPole` stays. A coarser δ still never refuses where a finer one meshes: a piece's count is monotone in `h`, and so is the search's.

**The fold budget** (`trimmed::MAX_FOLD_ROUNDS`, 6 → 32) is a cover, not the cure. Beside a sphere's pole a triangle well-shaped in the CDT's plane stands edge-on on the sphere; the cure is a plane right at both poles, filed (P2, H). A fold round splits the folded triangle at its centroid; at 1e-3 the splits converge on one limit point (12 rounds at most, measured, `crates/mesh/README.md`'s termination bullet), and at 1e-7 they multiply the folds and never converge. While a fold is being cured, the cure's own debris (`UnresolvedWinding` on the curing face: a triangle the splits drove inside the rounding) refuses as the fold that asked for the rebuild; every other refusal keeps its own type (`trimmed::mid_cure`). Measured: only that debris and the fold reach a cure today, over `mesh` whole and `sweep`'s meshing modules at the three ε rows.

**The join's split at a held vertex** (`join::split`, `join::landing`). The split reads every side's point against the vertices its patch holds before it cuts any, so its answer cannot turn on the order the sides come in, and refuses `Triangulation` where a point is a held vertex. That is the apex of one of the side's triangles to `f64`, read by the winding read on the halves the split would make (`validate::resolved_normal`, which takes no ε), or a vertex that is no corner of the side's triangles, read by distance against the rounding allowance. Minting there would put a piece on two copies of one point (a fin, or `FoldedTriangle` where the fold read takes it). A cure (split at the apex, mint nothing) exists and is not built: on a face that reads folds on its own triangles, the triangle that would hold it reads as a fold first and the fold's cure re-lays the face, and none was found that reaches it: none in a 300-cell census beside a sphere's pole, and none at a cone's apex, where it was sought (`work/tesslane/a-split-point-on-its-own-triangles-apex-refuses-where-a-cure-is-possible.md`). The band was the other candidate for "is this point that vertex" and was measured and not taken: identifying the point with a vertex at the band is a classifying ε read that flips in the tree (`reach_probes::a_needle_funnel_cut_at_its_apex_meshes_at_every_delta` puts a split point 3.4e-10 from a held apex: one vertex at ε 1e-9, two at 1e-12), and under it that row went red at ε 1e-6. Planar faces cut as before. The side lookup is one helper, `join::on_side`.

**geom-brep.** `Pcurve::speed_reader` / `SpeedReader::bound` is bit for bit `speed_bound`, with a projected net's span table read once per side instead of once per piece. `work/tesslane/a-nets-speed-table-is-rebuilt-on-every-ask.md` notes what is left.

## Measured (release)
**On PR 8033's head, before main's merge, not re-taken** (uniform → graded; main has since changed the lattice steps):
| pose | uniform | graded |
|---|---|---|
| tilted pair, d 1e-3, δ 1e-2 | 22,640 pts, 0.12 s | 293 pts, 8 ms |
| tilted pair, d 3e-4 … 1e-5, δ 1e-1 … 1e-3 | `ChordBudget`, or up to 6.7 s | meshes ≤ 0.15 s |
| r 1e-3 ball on the sphere | 16,001 pts, 2–3 s | 97 pts |
| rod by the pole, gap 1e-6, δ 2e-4 | 17,967 pts, 29 s (A∖B 178 s) | 1,095 pts, 0.3 s |
| cone ∪ ball, circle d from the apex, d 1e-2 … 1e-5 | — | 29–40 pts at δ 2e-2, flat in d |

**The yardstick** (`chords::tests::near_a_pole_the_count_grows_as_the_log_of_the_distance`), on `3f19863361`: the busiest edge at δ 1e-2 holds 144, 212, 276, 344, 412 chords at d 1e-2 … 1e-6, +64 to +68 a decade, against the argued bound of 159; uniform multiplies by ten a decade. Which d each ε row reads is under "What still refuses".

**The fine δ** (`at_a_fine_delta_…`), re-taken after the carrier-count change: the tilted pair at δ 1e-4 holds 2,804 chords at d 1e-5 (3,471 asks, finishing by itself) and 3,330 at d 1e-6 (the cap, 4,095 asks, piece for piece the finished search's 3,330 at 4,141). The whole span asks 10⁷–10⁸.

**The rod by the pole** (a∖b, ε 1e-12, on `3f19863361`): every δ from 2e-1 to 2e-4 meshes closed (41/82 vertices/triangles at the three coarsest, 6920/13840 at 2e-4). Its cap's triangle on the two chord points across the pole axis and the pole vertex reads as a fold: one fold round re-lays the cap, and the join is handed no side there. At ε 1e-9 that triangle does not read as a fold, and the split mints a point 1.45e-13 from the pole vertex, 270 times the winding allowance (filed, below).

**The 300-cell census** (ε 1e-12, beside a sphere's pole): every cell meshes closed and within δ on `91d8b9a9f2`, and no split point is a held vertex.

**The cost on bodies with no edge near a pole.** Base → this PR (a review's measurement, unloaded): cone and ball at d 1e-2, 0.14 → 0.22 s (δ 2e-2), 0.14 → 0.28 s (2e-3), 0.18 → 0.36 s (2e-4); the rod far from the pole 0.106 → 0.172 s. Where it goes (before `91d8b9a9f2`, loaded, as shares): on the cone and ball the search is 40–47 % of the call over 55–459 asks, about 0.4–1.5 ms an ask, and its two section edges gain (60 → 21 and 97 → 28 chords at δ 2e-2). No root that is already tight is searched, so the cost is the speed bound's own evaluation on spline-section images; it is filed.

**Suite totals** (edges scheduled, asks, chords) were taken with main at `ef8ec2442a` and are not re-taken: 144,226 edges, 213,838 asks (at most 3,471 for one edge), 21.3M chords.

## What still refuses (final head, δ 2e-1 … 2e-4)
- `FoldedTriangle`: the circle 1e-7 from the pole, under a∪b, b∪a and a∖b, at δ 5e-2, 3e-2, 2e-2, 5e-3, 2e-3, 5e-4 (it meshes at 2e-1, 1e-1, 7e-2, 1e-2, 1e-3, 2e-4; re-taken on `3f19863361`). The rows pin it on their own grids (5e-2, 2e-2, 5e-3), and the trimmed face's at δ 5e-3.
- `ThroughPole`: a circle through the pole (d 1e-8).
- The tilted pair at d 1e-7: the union refuses (LATHE's row; not re-taken).
- Main's departure read (PR 8579) refuses `Escalated` on `curve_face_departure` at ε 1e-9 for two poses this PR's rows build, pinned to that refusal and standing down loudly, citing `work/splice/a-sphere-section-edge-within-the-band-of-its-partner-refuses-its-departure.md`:
  - the r 0.01 ball whose circle passes 1e-5 rad from the unit ball's pole, every op, against the unit ball and the trimmed ball (`spheres_crossing_off_every_edge`'s three beside-a-pole rows). Those rows run at the default band only, so the meshing at that pose is read at no ε row until the boolean builds it again; 1e-3 and 1e-7 bracket it;
  - the tilted pair at d 1e-4 unspun (`chords::tests::spun_pair`'s table).
- `Triangulation` from the join's split at a held vertex: reached by no body found.
- **The yardstick's decades by ε row.** ε 1e-9 reads d 1e-2, 1e-3, 1e-5, 1e-6 (d 1e-4 stood down); ε 1e-6 reads 1e-2 … 1e-5 (d 1e-6 stood down); ε 1e-12 reads 1e-2, 1e-3, 1e-5, 1e-6 (d 1e-4 stood down). Every decade is read at some row; the d 1e-4 count only at ε 1e-6. Where a pose is stood down the row reads the step across it as one, bounded by the levels of both decades.

## The ε rows
Where a boolean does not answer at an ε row, the row passes over that pose, says so, and is pinned to the refusal (red once the pose builds):
- the tilted pair at d 1e-6, ε 1e-6: `bool_vertex_face_side`, 1.4e-6 inside the band;
- d 1e-4 unspun, ε 1e-12: `pcurve_azimuth_period`, 1.25e-12 from a full turn (`work/pcert/azimuth-period-gate-escalates-between-two-pass-readings.md`);
- d 1e-4 unspun, ε 1e-9: `curve_face_departure` (above);
- the cone's apex at ε 1e-6: the union refuses `GermSectionUnbuilt (TubeStraddles)` at d 1e-2, 1e-3, 1e-4 (`work/ssiarith/a-ball-beside-a-cone-apex-misses-a-march-component.md`);
- the rod a millionth short at ε 1e-6: `bool_vertex_face_side`.
The side-order row runs at d 1e-5, which builds at every ε.

**Legs** (release, `--profile ci --ignore-default-filter`, slow set in), on `828def5e06`:
- `mesh` whole: ε 1e-9 623/623, ε 1e-6 623/623, ε 1e-12 622/623 (rows killed for memory at four jobs pass at one). The one red, `perf1_torus_sizing::torus_sizing_sweep_is_sound_tight_and_on_the_ideal`, is red on main alone.
- `sweep`'s 66 meshing modules: ε 1e-9 656/659, ε 1e-6 655/659, ε 1e-12 651/659; every red is a boolean refusal before meshing, the same rows failing on main.
- Hosted, on `9c0aa44abd`: `gate ok`, `test (kernel)` (slow-set step 50/50), `test (app)`, lint, the budget meter and closure.

## Rows
- `schedule`: the plateau, a flat profile, the switch, the near-pole phase, the exhausted budget, a half at most half its piece, a later sub-arc cut first, an unread half, an unread root; `keeps()` holds three rows' pieces at or above their floors.
- `chords`: sub-arcs and joints; a step that is not a length; `⌈s·ℓ/h⌉`; the side order; every chord sampled within a step; the yardstick, the cone's apex, the fine δ and the sixteen spins, each reading the premise (`premise_holds`); the carrier's share (every `n` to 2,000; a jointed edge exactly `m·⌈n/m⌉`, `n` to 300, `m` to 6); `Side::over`'s unread arm; `MAX_COUNT`. One helper (`sides_on`) assembles a schedule at the carrier's own count.
- `join`: a split at a held vertex is refused, at the pole and at a regular vertex, nothing cut; every side is read before any is cut (both orders refuse `Triangulation`; the pole side alone is cut and refuses `FoldedTriangle`, and each refusal is told from the other); `landing`'s stray-vertex and two-apex arms and its second half.
- `trimmed`: mid-cure, only the cure's debris is renamed the fold.
- `sweep`: the circle beside the pole across the δ sweep (closed, wound outward, the volume within the chordal deficit); the three rows' 1e-5 refusals.
- `mesh::spline_section_trims`: the rod by the pole meshes at every δ, at ε 1e-12 three coarse δ too; the rod a millionth short meshes at δ 1e-1 and 5e-2.

**Mutants.** Red on the first fix pass's head: a tie cuts, never cut, the whole span's bound everywhere, the budget off by one, a joint one ulp off, the bound over half or the mirrored piece, the carrier's share dropped, prune at four times the floor, the cap at 2⁶, the first side only, no half clamp, creation order, a NaN speed, a sign-set step, the fold budget at 6. Held since, each red then green: an unread root cut; `Side::over`'s unread arm asking anything finite; the mid-cure rename past its debris; `landing` reading only the first of a triangle's two halves; the two-apex arm answering one apex; sides split in the order given. Left green, and why: prune at the floor unrounded and the root reading its sides piecewise are equivalent in output; the mid-cure mutant run against `sweep` is inconclusive, since the rows that reach a cure now refuse their departure before meshing (the lib row holds it).

**Rows that assert a count or their own computation**, swept over every row this PR added or edited: premise reads added to six; two `schedule` rows (a half at most half, a later sub-arc) are held by the exact-pin rows beside them; the `route_rows` re-pins sit on meshes `tessellate`'s certificate holds within δ. Not swept: rows this PR's code moved without editing them.

## What moves
- `sweep`: `tilted_sphere_pair::a_section_passing_near_a_pole_or_through_it_builds` meshes at 1e-5; `spheres_crossing_off_every_edge` at 1e-7 is Folds ×3 + Draws ×3, and `Want::Budget` is gone.
- `mesh` `route_rows`, re-pinned on main's merge: the four `x0 = 0.3` sliced-ball cells and the K stream's "ball less a slab turned 0.3" (153, 302) and "at 0.3 turned 2e-9" (102, 200).
- **Renders.** `sheave.png` is byte for byte its frame before this PR.
- **Slow set**: the δ-sweep row, the rod a millionth short, the fine-δ row.

## The sweep: a point the mesher constructs on a point the patch holds
Pattern: every production site in `crates/mesh/src` that mints a vertex (pushed or extended), then a probe per class.
- `join::split`'s cut: fixed (refused, above).
- The chord pass's chord points: probed against every body vertex over `mesh` (three ε) and `sweep`'s meshing modules (ε 1e-6, 1e-12). One point within the rounding allowance: `a_pierce_held_in_a_curved_face::a_plane_face_holding_the_pierce_over_a_cylinder_builds_in_every_op_and_order`, δ 1e-4, 4.6e-16 from three body vertices at the pierce point (filed); the row meshes. `winding_rows`' frustum fixtures are within ε but distinct to `f64`, on purpose.
- The trimmed lane's inserts: a chart-equal duplicate refuses (`insert_points`); a probe over `mesh` at ε 1e-9 found one within 1e-9 of the polygon, in a unit row whose subject it is.
- The rectangle lane's points refuse at an existing CDT vertex (argued, not probed).
- **What the pattern could not match:** identity in the chart is not identity in 3-D (a singular row, a seam). That was probed for the join, the chord pass and the trimmed lane (at ε 1e-9 only), not for the rectangle lane. Outside `mesh` (vertices `topo` mints) was not swept.

## Filed or added to
TESSLANE:
- New: `work/tesslane/the-sphere-arm-triangulates-in-one-affine-image-of-its-chart.md` (P2, H).
- New and closed here: `work/tesslane/the-join-splits-a-side-through-a-pole-at-the-pole-vertex.md`.
- New: `work/tesslane/a-split-point-1e-13-from-a-held-vertex-is-minted-as-a-second-vertex.md` (P3, M).
- New: `work/tesslane/a-split-point-on-its-own-triangles-apex-refuses-where-a-cure-is-possible.md` (P3, M).
- New: `work/tesslane/a-chord-point-lands-on-a-body-vertex-at-a-held-pierce.md` (P3, E).
- `work/tesslane/a-projected-circles-azimuth-bound-is-loose-away-from-its-pole-approach.md` (P2): the yardstick re-taken.
- `work/tesslane/a-nets-speed-table-is-rebuilt-on-every-ask.md`: what the reader cures and leaves.
- New, at closing: `work/tesslane/the-chord-schedules-search-costs-near-half-a-small-bodys-meshing-call.md` (P3, M) and `work/tesslane/chords-axis-count-and-sizings-ceil-count-are-two-spellings-of-one-count.md` (P4, M).
- `work/tesslane/a-body-thinner-than-delta-meshes-inside-out-and-nothing-refuses-it.md` (P1): a second family, a thin ring a review measured inside out at δ 1e-1 on base and head alike.

Other programs:
- `work/splice/a-sphere-section-edge-within-the-band-of-its-partner-refuses-its-departure.md`: the four mesh rows that now wait on its refusal.
- New, on GREEN's slate: `work/green/the-tours-wall-time-about-doubled-on-main-during-2026-12-06.md` (P2), found while closing.
- `work/inside/point-in-solid-refuses-a-ruled-face-a-spline-bounds.md`: the cone less a ball beside its apex refuses `PartialConeFace` at d ≤ 3e-3.
- `work/pcert/azimuth-period-gate-escalates-between-two-pass-readings.md`: the ε 1e-12 pose.
- `work/ssiarith/a-ball-beside-a-cone-apex-misses-a-march-component.md`: the ε 1e-6 refusals.

## What was not run
- The demo roots: no public signature moved after the first head, where `ChordBudget`'s removal was checked against both.
- `sweep` whole: only its meshing modules and the files touched.
- After main's fold-read merge, `landing` was re-logged over `mesh` at ε 1e-9 only (three slow rows cut off by time); hosted CI ran the rest.
- A spindle sheet under the split; a torus or spline face under `landing`.
- A crease-joint body (none reaches an arc rim of several sub-arcs on a lattice-reading face; the joint claim is held on flat sides and by reading).
- The PR 8579 refusals on main's own tree, whose copies of the beside-a-pole rows expect those poses to build.

## Review
Dual, sequential: a first review, a fix pass, a second review of the whole unit, then two delta reads of the join's fix. The last fix list (the cure's deletion and its rows) was taken on the orchestrator's read. The rulings made along the way, and the classes they point at, are in `work/tesslane/log.md` (the 2026-12-07 entry); the experiment's row is `docs/second-reviewer-log/rows/PR-8331.md`.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01BJC3B1cF4p5C8uaoTcK91p
