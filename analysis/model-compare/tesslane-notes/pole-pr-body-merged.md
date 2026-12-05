**Title:** tesslane: a circle near a sphere's chart pole meshes; the chord schedule is graded along the edge

Closes `work/tesslane/a-tilted-circle-near-a-sphere-pole-refuses-at-the-sphere-arm.md`, except the 1e-7 circle's folds (below).

## What changed

**The rim-chord rule is now stated per chord, not as a count over the whole span.** README `[mesh.sizing]`, rim-chord bullet:

- before: "on each chart axis, a boundary's chord count is at least its image's speed along that axis times the parameter span, over the face's lattice step on that axis."
- after: "each boundary chord's image, on each face of the edge that reads a lattice, spans at most one lattice step on each chart axis, certified per piece of the edge from the image's speed bound over that piece. The pieces are the edge's least dyadic partition (`schedule.rs`), so a boundary is chorded finely only where its image is fast."

The premise the lattice theorem reads ("A boundary chord spans at most one lattice step") is untouched. The count sentence was the description of `b17f584ba57`'s code and re-words with this code (ruling, 2026-12-05). `chords.rs`' module doc moves the same way: "interior points are `carrier(t₀ + (t₁−t₀)·i/n)`" becomes "`a + (b − a)·i/k` within a piece `[a, b]` of `k` chords".

**The schedule (`chords::Schedule::of`, `mesh/src/schedule.rs`).**
- A piece `[a, b]` asks the largest of each lattice-reading side's `⌈max(s_u·ℓ/h_u, s_v·ℓ/h_v)⌉` and the carrier's share `⌈ℓ·n/Δt⌉`. Each side's `(s_u, s_v)` is its speed bound over that piece alone.
- Pieces: the least dyadic partition of each sub-arc. Crease joints are forced cuts at `t₀ + Δt·sub_arc_joint(k, m)`, the expression `sweep::skin` places its knots with.
- One family. A cut is kept only if it asks strictly fewer chords (a tie goes uncut). An edge no cut helps is one piece, minted `t₀ + Δt·i/n`, the expression the uniform schedule used. With joints, the uncut sub-arcs ask at most the old settled count, so no edge is finer than the uniform schedule.
- Order-free: the sides are read as a set.
- Stopping: a piece is a leaf where it asks at most `max(2, ⌈9/8·floor⌉)` (`PIECE_SLACK`). The floor is a lower bound on any partition's ask: chart displacement for images whose bound reads the span (projected, spiric, general), `s·ℓ/h` for span-free ones, and the carrier share. A cut is kept when the halves' best partitions ask less, so a plateau one cut deep does not stop it.
- Work: `MAX_PIECE_ASKS` = 2¹² asks per edge. A cut asks both halves first, and only while two asks remain. On exhaustion every uncut piece keeps its own count: sound, never finer than uniform, never a refusal. The most any re-taken pose asked was 1,615.

**Retired:** `trimmed::MAX_SPHERE_EDGE_CHORDS`, `AnalyticRow::chord_budget`, and the public `SphereTrimCause::ChordBudget`. Its readers outside `mesh`:
- the Python note, through `name()` ("chord_budget"); no stub or test names it;
- tracker rows `the-sphere-trim-shape-refusal…` and `a-needle-cone-through-its-apex…`, both updated;
- the closed row `sphere-face-bounded-by-a-tilted-circle…` and DUAL-REVIEW-LOG, history, left as they are;
- the demos' "chord budget" means δ, which is unrelated.

`ThroughPole` stays, and `sizing::MAX_COUNT` still bounds each edge. Retiring the budget keeps its property (a coarser δ never refuses where a finer one meshes): a piece's count is monotone in h, so the least partition is too, short of an exhausted search, which no pose reaches.

**geom-brep:** `Pcurve::speed_reader` / `SpeedReader::bound` is bit for bit `speed_bound`, with a projected net's `span_speed_upper_bounds` read once per side instead of once per piece. That per-piece read was the 10–20 ms behind the first cut's 2–35 s net cells.

## Measured (release; uniform on base `24cb41990c5` → graded)

| pose | uniform | graded |
|---|---|---|
| tilted pair, d 1e-3, δ 1e-2 | 22,640 pts, 0.12 s | 293 pts, 8 ms |
| tilted pair, d 3e-4 … 1e-5 | `ChordBudget`, or up to 6.7 s | meshes ≤ 0.15 s (d 1e-5 at δ 1e-1 folds) |
| circle beside a pole 1e-5, and the trimmed face's | 3 folds, 31,430 pts | draws ×6, ≤ 261 pts |
| the same at 1e-7 | `ChordBudget` ×6 | 3 draws + 3 folds |
| r 1e-3 ball on the sphere | 16,001 pts, 2–3 s | 97 pts |
| rod by the pole, gap 1e-6, δ 2e-4 | 17,967 pts, 29 s (A∖B 178 s) | 1,095 pts, 0.3 s |
| rod, gap 1e-2 / −0.05 (section far from the pole) | median 0.108 s | median 0.150 s (0.169 s on this head); 149 → 104 chords at δ 2e-4 |
| cone ∪ ball, circle d from the apex, d 1e-2 … 1e-5 | — | 29–40 pts at δ 2e-2, flat in d |

The yardstick: +92 to +96 chords a decade of d on the tilted pair, against the argued `4·⌈π/(2h_u)⌉·log₂10` = 159. Uniform would multiply by ten a decade.

## What still refuses (on this head: PR 8033's `06c254b763`, main `56e1786ff69`)
- `FoldedTriangle`: the 1e-7 circle's six cells (beside the pole and on the trimmed face; each union and `a ∖ b`), pinned as such in `spheres_crossing_off_every_edge`.
- Before PR 7573's fold point was merged in, these folded too: the tilted pair d 1e-5 at δ 1e-1, the ringed tube at δ 2e-2, and the rod by the pole at gap 1e-4 and 1e-6, δ 2e-2. On this head they mesh and pass volume and outward winding (rod: 121 pts).
- The rod at gap 1e-6 / δ 2e-2 was the one fold the grading caused (uniform drew it). Its triangle was the pole vertex plus each arc's chord point at its closest approach (u = π/2 and 3π/2, 7.7e-4 either side), points the halving lands exactly on the symmetric approach. The three are collinear in 3-D to 1e-6, so the triangle stood on its edge. The fold point's interior split cures it: the mesh passes the independent winding and volume oracles.
- `ThroughPole`; the tilted pair at d 1e-7 (the union's own refusal, a lathe row).

## PR 7573's pair trigger, re-taken
Over `sweep`'s 72 meshing modules (241 tests whose meshes both runs read): trigger on 7,567,798 triangles, off 7,557,508. The trigger adds 10,290 (0.14 %) where it added 413,416 (4.9 %) on main.
- Lens rows: 28,720 → 31,364 and 28,516 → 31,096, where they were 189,772 → 433,656 and 132,172 → 301,672.
- `snowman::a_cap_thinner_than_delta_encloses_its_volume` is the trigger's own witness: 12 → 3,604, and it fails with the trigger off.

## Rows
- `schedule`: plateau; flat; exhausted; the switch (one under is cut, a tie is not); the near-pole phase (spread under ¼; measured 2%).
- `chords`:
  - side order, bit for bit;
  - the log yardstick;
  - the circle over sixteen spins: within a tenth, and a seam vertex on the approach halves the count, both pinned;
  - the cone's apex (slow);
  - the arms row now checks every chord's chart step ≤ h, n ≤ the uniform count, and every joint a chord point;
  - `the_joints_are_settled_after_every_sides_raise` on flat sides (the corpus has no rim of several sub-arcs: loft, elbow and tube walls all have one sub-arc).
- geom-brep: the reader answers the image's own bound on every chart.
- Mutants, each caught: a tie that cuts; never cutting; the whole span's bound on every piece; the budget off by one; a joint one ulp off.

## What moves
- `sweep` `tilted_sphere_pair::a_section_passing_near_a_pole_or_through_it_builds`: 1e-4 and 1e-5 now mesh, checked for volume and winding.
- `spheres_crossing_off_every_edge`: 1e-5 draws ×6; 1e-7 is Folds ×3 + Draws ×3; `Want::Budget` is gone.
- `mesh` `route_rows`: the four `x0 = 0.3` sliced-ball digests (185 → 165 vertices), and two K-stream rows. On this head "ball less a slab turned 0.3" reads `0x04c3_a29c_6ff4_6132` (228 vertices, 452 triangles), with PR 7573's join. The `x0 = 0.6` cells hold.
- Memo digests move wherever an edge's points do.
- Renders: any sphere, cone or torus face cut by a tilted curve. The head commit carries `[render]`, so the render lanes run once the PR is ready; look at the re-baselined frames before merging.
- Slow set: the spin row (0.26 s) and the cone row (8 s, its booleans).
- Suites on this head:
  - `mesh` all pass (release, slow set included; 598 of 599 at first, the K row since re-pinned and passing);
  - `sweep`'s 72 meshing files: 687 of 692; the 5 that fail, fail identically on the base;
  - clippy `-D warnings` (mesh, geom-brep, sweep, all features), `scripts/run-gates.sh`, `work.py lint` and the slow-set name check all pass.
- Unrelated: `geom-brep` `curve_pair::pose::window::oracle::a_window_reading_the_dense_distance_contradicts_is_pinned_red` is red on the base `24cb41990c5` alone, with the same message.

## Filed
- `work/ssiarith/a-ball-beside-a-cone-apex-misses-a-march-component.md`: at d 1e-6 the cone × ball union trips `march_cone_ruled`'s coverage check.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01BJC3B4T9DZqioYSiCAE9GA
