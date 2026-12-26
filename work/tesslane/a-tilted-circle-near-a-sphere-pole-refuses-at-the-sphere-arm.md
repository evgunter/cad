---
id: a-tilted-circle-near-a-sphere-pole-refuses-at-the-sphere-arm
kind: issue
title: a sphere face whose tilted circle passes near a chart pole refuses at the trimmed lane's sphere arm
status: closed
opened: 2026-10-28
priority: P1
cost: M
closed: 2026-12-07
pr: 8331
---


Filed by TESS's sphere-arm unit
(`sphere-face-bounded-by-a-tilted-circle-has-no-tessellation-lane`).

**Measured.** The trimmed lane's sphere arm bounds each boundary
chord's UV step by its lattice steps, from a closed-form speed bound
of the circle's image (`geom_brep::Pcurve::speed_bound`):
`|u′| ≤ |p′|/ρ`, which grows as `1/cos v` toward a pole. The chord
schedule is uniform in the carrier parameter, so a circle passing a
pole at polar distance `d` is chorded everywhere as finely as its
closest approach needs, about `1/d` times the chords an arc a row away
needs.

**The cap (since PR 5920's fix passes).**
1. The first cut refused at a tuned `d < h_v/16`. Its review measured
   that as both too eager (at `d = 1e-3` the face meshes clean with
   the share at zero) and growing with δ.
2. A second cut capped one edge at the whole sphere's lattice count.
   That was perverse in δ, refusing the unit balls at `(0, 0, 0)` and
   `(1, 0.8, 0)` at δ ≥ 2e-2 while they mesh finer.
3. A third held the schedule to `sizing::MAX_COUNT` alone, and the
   second review found the hang that leaves: the face's CDT took 26 s
   per attempt at `d = 3e-4` (debug), quadratic in its incremental
   insertion.

**What ships.**
- **The CDT is bulk-loaded** (`TrimmedFace::insert_points`, spade's
  `bulk_load_cdt`, `O(n log n)`). In release the tilted pair at `d =
  3e-4` meshes or refuses in 0.2–0.3 s.
- **A stated per-edge work budget.** `trimmed::MAX_SPHERE_EDGE_CHORDS`
  (2¹⁶) bounds the chords the sphere's tightening may ask of one edge;
  past it the arm refuses `SphereTrimShape { cause: ChordBudget }` at
  once. Its doc states the measurement: 3.7·10⁴ boundary points mesh in
  0.2–0.3 s, and 5.7·10⁵ take 18–62 s per attempt even bulk-loaded.
  It is a count, so a coarser δ, which asks fewer chords, never refuses
  where a finer one meshes.
- An arc whose speed bound fails (`ρ² ≤ 0`) refuses `ThroughPole`.

Release wall times on the tilted pair (the radical circle `d` from the
pole), after both changes:

| d | δ 1e-2 | δ 4e-2 |
|---|---|---|
| 1e-3 | meshes, 46 ms | `FoldedTriangle`, 26 ms |
| 3e-4 | `FoldedTriangle`, 0.18 s | `FoldedTriangle`, 0.32 s |
| 1e-4 | `ChordBudget`, 28 µs | `FoldedTriangle`, 1.7 s |
| 3e-5, 1e-5, 1e-7 | `ChordBudget`, under 30 µs | `ChordBudget`, under 10 µs |

What remains is the folds: near the pole the uniform lattice leaves a
triangle folded over the chord beside it, which the winding census
refuses (`FoldedTriangle`) when its grid-drop retries do not clear it.
At `d = 1e-3`, δ 4e-2, the fold has no grid corner to drop (all three
corners on the boundary); a chord refinement there, not a grid drop,
is what would cure it.

Pinned:
- `crates/sweep/tests/tilted_sphere_pair.rs`:
  - `a_section_passing_near_a_pole_builds_and_one_through_it_refuses_typed`:
    `ChordBudget` at 1e-4 and 1e-5, δ 1e-2;
  - `a_circle_near_the_pole_meshes_at_a_coarse_delta`: 1e-3 meshes at
    δ 1e-2 and 4e-2. At 4e-2 the boundary-only fold is a triangle with a
    side the other ball's face may make too, so the trimmed lane's
    shared-side cure (carried to the sphere arm by
    `work/tesslane/a-cone-face-near-its-apex-meshes-an-edge-of-four-triangles.md`)
    splits it, and the fold goes with it;
  - `a_section_near_a_pole_meshes_at_every_delta`: the (1, 0.8, 0)
    pose at every δ from 0.1 to 1e-3.
- `crates/sweep/tests/spheres_crossing_off_every_edge.rs`,
  `a_trimmed_face_cut_beside_its_pole_builds` (a ball of radius 0.01
  whose circle passes the pole, δ = 5e-3):
  - 1e-3: every op draws;
  - 1e-5: three ops draw and three refuse `FoldedTriangle`;
  - 1e-7: `ChordBudget`.

**What a fix owes.** A chord schedule or a chart that follows such a
circle without the uniform `1/d` cost: a schedule graded toward the
closest approach (the chord pass's schedule is uniform by design and
shared by both faces, so this is a change to that contract), or a
face-local sphere chart whose poles are off the face, in which the
circle is nowhere near a pole and the polygon is read from the chord
points' 3-D positions rather than the stored image; either retires
the budget and the folds together.

- 2026-11-14 — moved from TESS to TESSLANE by `git mv` when TESS and TESSSIZE merged into their successor TESSLANE (`docs/doc-ledger/tess-and-tesssize-leave-the-tracker.md`), id and body unchanged.

## As a ring (2026-11-14, TESSLANE unit 3)

A tube of radius 0.3 tilted 0.22 about `x` and turned 3 about `z`, on
`ball_poled_z(√2)`, rings a ball face about 0.006 rad from its pole. The
ringed ops (both unions, ball ∖ tube) refuse `FoldedTriangle` at
δ `2·10⁻²` and mesh at `5·10⁻³` and `10⁻³`; turned 0 about `z`, they mesh
at every δ. Pinned by
`reach_probes::ringed_curved_faces_that_still_refuse_answer_by_cause`.

## At a face target of δ

Measured by stage 1 of
`a-refused-certificate-adds-a-point-and-no-face-sizes-below-delta`
(2026-11-23), behind switches that do not ship, with the sphere arm
sized at δ where it sizes at δ/2 today. Five meshings that mesh today
refuse `FoldedTriangle`, all of them this shape, the same at ε `10⁻⁹`,
`10⁻⁶` and `10⁻¹²`:

- `sweep`'s `tilted_sphere_pair::a_circle_near_the_pole_meshes_at_a_coarse_delta`,
  its second body at `δ = 4·10⁻²`, all four sphere faces. Five fold
  rounds drop lattice nodes and the pass after them still folds. Today
  each meshes in one pass and one shared-side round, 6,143 triangles.
- `mesh`'s `reach_probes::ringed_curved_faces_that_still_refuse_answer_by_cause`,
  the near-pole tube on the ball, its ringed sphere face at
  `δ = 5·10⁻³`: a fold with no lattice corner, on the first pass. Today
  that face folds at `δ = 2·10⁻²` and meshes at `5·10⁻³`.

**The fold is not monotone in the target.** The tilted pair's faces at
`δ = 4·10⁻²`, by the share of δ the arm sizes at: 1.0 folds, 0.9 and 0.8
mesh, 0.7 folds, 0.6 and 0.5 mesh.

**More fold rounds do not clear it.** With 20 and with 60 rounds where
`trimmed::MAX_GRID_RETRIES` allows 6, the same four faces still fold.

**A refused certificate's correction does not reach it.** No triangle
of these faces reads over δ: their worst certificates are 0.934 δ and
0.956 δ.

## 2026-11-23 — the fold gets a point (branch `tesslane/join-split`)

The winding census now splits every folded triangle by a point inside it, on its own budget (`trimmed::MAX_FOLD_ROUNDS`), where it dropped lattice corners and refused a fold with none. The near-pole tube on the ball (`mesh`'s `reach_probes::ringed_curved_faces_that_still_refuse_answer_by_cause`) meshes at δ 2e-2 as at 5e-3 and 1e-3, every op, at all three ε; `sweep`'s `tilted_sphere_pair::a_circle_near_the_pole_meshes_at_a_coarse_delta` meshes at 4e-2 with the shared-side insert it leaned on retired, at the trimmed lane's headroom and at δ itself (one fold round, 188 points on each of the four sphere faces). The `ChordBudget` refusals above are a chord count and are untouched.

## Evidence (2026-11-23, ORBIT `orbit/one-sphere-escape-cut`)

That branch retires the boolean's re-chart of a closed ball: every sphere escape is now cut in on the ball's own chart, so a section circle that lies beside the ball's own pole stays there. Before, the re-chart turned the pole onto the centre line, away from the circle. `crates/sweep/tests/spheres_crossing_off_every_edge.rs` `a_circle_beside_a_pole_builds` (now `a_circle_beside_a_pole_builds_though_the_mesher_refuses_it`) moves onto this row. Every op of the unit ball against a radius-0.01 ball whose circle passes 1e-5 rad from the unit ball's pole builds at its closed form, tier-3 valid. Both unions and the unit ball's difference then refuse `FoldedTriangle` at δ 5e-3, and the other three draw. At 1e-7 rad all six ops build and then refuse `SphereTrimShape { ChordBudget }`. Those poses drew before. The re-chart had been keeping such poses off this arm, and now nothing does, which may bear on this row's band.

## Re-banded P1 (2026-11-23, ORBIT, from PR 7602's dual review)

PR 7602 turned this row from latent into a regression of drawn geometry. On main, the boolean's rotation re-chart kept a section circle off a closed ball's chart pole, so these poses drew. PR 7602 retires that re-chart and cuts every escape in on the ball's own chart. A circle 1e-5 or 1e-7 rad from the ball's internal chart pole now builds at its closed form but no longer draws: `FoldedTriangle` on the pole's side at 1e-5, and `SphereTrimShape { ChordBudget }` for every face at 1e-7 (`crates/sweep/tests/spheres_crossing_off_every_edge.rs`, `a_circle_beside_a_pole_builds_though_the_mesher_refuses_it`). The pole is a chart choice the user cannot see, so a part that drew stops drawing for no reason the user can act on. That is P1 (`work/README.md`, Priority). Re-banded by the orchestrator's ruling on the review. (ORBIT, `orbit-escape`)

## 2026-12-02 — a spline section near the pole pays the same uniform schedule (TESSLANE, `a-sphere-or-torus-face-a-spline-section-bounds-meshes`)

A fitted section's projected image is chorded on the same rule, uniform in the carrier's parameter and as fine everywhere as at the image's nearest approach to the pole axis. Measured at δ 5e-3: a ball r 0.3 across a cylinder's wall, the loop 0.09 m from the axis, asks 58 chords of a half loop where the latitude alone asks 18; a thin rod whose wall passes 1e-6 m from the pole (the section 7.7e-4 m from the axis) asks 3,592 of one arc, and the union's sphere face then carries 8,256 triangles and takes 28 s at δ 2e-4. A bound on the image's chart LENGTH is available from the same per-span readings (Σ bound × Δt: 3.18 against sup × span = 10.5 on the wall pose's azimuth), and using it needs a schedule that is not uniform in the parameter.

- 2026-12-05 — (TESSLANE, `tesslane/certificate-decides` integrated with `tesslane/join-split` at 0ac014e78ff) **The cells that fold at a face target of δ mesh with the fold split by a point inside it.** On the integrated tree, dev, ε `10⁻⁹`: `mesh`'s `reach_probes::ringed_curved_faces_that_still_refuse_answer_by_cause` (the near-pole tube on the ball, A ∪ B, δ 5·10⁻³), `sweep`'s `tilted_sphere_pair::a_circle_near_the_pole_meshes_at_a_coarse_delta` (the second body at δ 4·10⁻²) and `sweep`'s `spheres_crossing_off_every_edge::a_trimmed_face_cut_beside_its_pole_builds` (δ 10⁻³) all pass, where each refused `FoldedTriangle` at δ sizing with the fold cured by dropping lattice corners. The tilted pair's mesh at δ 4·10⁻² digests the same at ε `10⁻⁹`, `10⁻⁶` and `10⁻¹²`; the ringed row's 54 meshings the same at `10⁻⁹` and `10⁻¹²`, and its 27 at `10⁻⁶` each the same as that cell at `10⁻⁹`; the third row meshes only at the default ε.

## Evidence: what the density costs where it meshes (2026-12-05, TESSLANE, PR 7573)

The circles of `sweep`'s `spheres_crossing_off_every_edge::a_circle_beside_a_pole_builds_though_the_mesher_refuses_it` (the 10⁻⁵ circle and the 10⁻³ ball, whose circle passes about 5·10⁻⁷ from its own poles) and `…::a_trimmed_face_cut_beside_its_pole_builds` carry 16,001, 31,430 and 1,601 chord points at δ 5·10⁻³ on `origin/main` (`080fefddfe`) alone, where the arm's π/4 cap asks 8 of a circle that small: the schedule above, uniform in the carrier's parameter, chorded everywhere as its approach to the pole needs. Each lens face is laid on those points alone, 16,016 to 31,455 triangles with PR 7573's split off (main's own lens faces, its in-lane shared-side insert laying points among them, reach 47,994 and 94,281). PR 7573's pair trigger fires on the lens as designed (two faces within δ, both laid on their shared points) and splits every inside side, which on these faces is +413,416 triangles over `sweep`'s meshing modules, 4.9 % of them, for a volume already 0.802 to 0.804 of the body's without it and 0.807 with it. That price is this density times three, and it is cured here, not in the trigger.

The multiplier, per row: the pair trigger takes the two lens rows' meshes from 189,772 to 433,656 triangles and from 132,172 to 301,672 (trigger off → on), about 2.3 times each, reproduced to the triangle by PR 7573's review. Whoever cures this density re-takes the trigger's cost on `sweep`'s meshing modules and the overhead figure PR 7573 gives, since the 4.9 % above is this class's.

## Dispatched (2026-12-05, TESSLANE, branch `tesslane/near-pole-circle`)

Letter M. Tier: dual review, sequential (`docs/SECOND-REVIEWER-PROTOCOL.md`): either route under "What a fix owes" changes what the chord pass or the sphere arm promises both faces of an edge, and a schedule or chart near a pole is logic a reading does not settle. Implementer on Opus 5.5. Stacked on PR 8033's branch (`tesslane/projected-spline-trims`, head `24cb41990c5`), whose chord pass and speed bounds this unit builds on; main's join (PR 7573) and PR 7615's sizing arrive by merge when those heads are up. Stage 1 measures and proposes; if the fix changes the chord pass's uniform schedule, the orchestrator rules whether that is a design fork before stage 2.

## Stage 1: where the count comes from (2026-12-05, TESSLANE, branch `tesslane/near-pole-circle` at `6641e5a451`)

Release, this branch's tree (PR 8033's head `24cb41990c5`: no PR 7573 join, so no fold point, and no PR 7615). "Edge pts" is the most points on one edge's polyline, "face tris" the most triangles on one face. The graded columns are a throwaway prototype (env-gated, not committed): `tighten` cut each trimmed-arm side's span in halves while halving lowered `⌈max(s_u·Δt/h_u, s_v·Δt/h_v)⌉`, read `Pcurve::speed_bound` on each piece, merged both sides' pieces (finest step per piece, the carrier's own step as a floor), and minted chord points at those parameters. Every graded cell that meshes passes `check_mesh`, and the trimmed lane certified every triangle. On `sweep`'s poses (the tilted pair at d 1e-3, 1e-4 and 1e-5, the (1, 0.8, 0) pair, and the circle beside a pole), every graded cell that meshes, 32 of them, also passes `differential::assert_meshed_geometry`: the volume enclosed, and every triangle wound outward.

**The tilted pair** (`tilted_sphere_pair`'s union, `s = 0.7 + d`; uniform → graded):

| d | δ 1e-1 | δ 4e-2 | δ 1e-2 | δ 1e-3 |
|---|---|---|---|---|
| 1e-3 | meshes 7,147 pts / 8,036 tris, 0.20 s → meshes 121 / 334, 4 ms | 11,314 / 12,287, 0.16 s → 165 / 614 | 22,640 / 24,279, 0.12 s → 293 / 1,932, 12 ms | `ChordBudget` → meshes 801 / 17,116, 72 ms |
| 3e-4 | meshes 23,831 / 26,652, **6.7 s** → 141 / 378 | 37,727 / 40,768, 3.8 s → 193 / 678 | `ChordBudget` → 341 / 2,034 | `ChordBudget` → 941 / 17,264 |
| 1e-4 | `ChordBudget` → 161 / 422 | `ChordBudget` → 221 / 734 | `ChordBudget` → 385 / 2,132 | `ChordBudget` → 1,057 / 17,380 |
| 1e-5 | `ChordBudget` → `FoldedTriangle` | `ChordBudget` → 273 / 838 | `ChordBudget` → 481 / 2,324 | `ChordBudget` → 1,313 / 17,932 |
| 1e-7 | the union refuses (`ResultInvalid`, `AzimuthPeriod` escalated: `work/lathe/a-section-circle-enclosing-a-one-band-spheres-pole-reads-its-one-turn-sweep-in-band.md`) | | | |

The (1, 0.8, 0) pair meshes at every δ either way: at δ 1e-3, 2,678 pts / 21,356 tris → 263 / 16,528.

**`spheres_crossing_off_every_edge`, δ 5e-3** (six ops: a∪b, b∪a, a∖b, b∖a, a∩b, b∩a):

| pose | uniform | graded |
|---|---|---|
| beside, 1e-5 | Folds ×3 (2.3–2.6 s each), draws ×3 at 31,430 pts / 94,281 tris (0.8–1.5 s) | **draws ×6**, 153–261 pts / 450–4,162 tris, ≤ 80 ms |
| beside, 1e-7 | `ChordBudget` ×6 | draws ×3 (217 pts / 642 tris), Folds ×3 (a∪b, b∪a, a∖b) |
| r 1e-3 on the sphere | draws ×6, 16,001 pts / 19,908 tris, 2–3 s | draws ×6, 97 pts / 4,004 tris, ≤ 13 ms |
| trimmed, 1e-3 | draws ×6, 1,601 pts / 5,402 tris | draws ×6, 95–140 pts / 3,943 tris |
| trimmed, 1e-5 | Folds ×3, draws ×3 at 31,430 / 94,281 | **draws ×6**, 153–261 / 4,058 |
| trimmed, 1e-7 | `ChordBudget` ×6 | draws ×3, Folds ×3 |

**`reach_probes::ringed_curved_faces_that_still_refuse_answer_by_cause`'s tube**: δ 2e-2 folds A∪B and B∪A either way (main's fold point cures it); δ 5e-3: 1,271 pts / 6,635 tris → 141 / 5,504; δ 1e-3: 2,840 / 29,660 → 299 / 27,114.

**The spline sections** (`spline_section_trims`' rod by the pole, wall `gap` short of it), uniform → graded, A∪B:

| gap | δ 2e-2 | δ 5e-3 | δ 1e-3 | δ 2e-4 |
|---|---|---|---|---|
| 1e-2 | 16 pts → 13 | 31 → 23 | 68 → 49 | 150 → 105 |
| 1e-4 | `FoldedTriangle` either way | 354 → 89 | 789 → 183 | 1,763 → 387 |
| 1e-6 | meshes 1,796 → `FoldedTriangle` | 3,593 pts / 8,254 tris, 1.1 s → 233 / 1,534 | 8,035 / 21,248, 3.1 s → 499 / 6,173 | 17,967 / 62,138, **29 s** → not taken (stopped) |

(A∖B at 1e-6, δ 2e-4: 17,967 pts / 107,796 tris, **178 s**.) The prototype's search is not costed: on a net every `speed_bound` restricts the net to the piece, and the rod's graded cells took 2–35 s where the uniform ones took 0.1–0.3 s, though they lay far fewer points. A schedule that ships needs the halving to stop where it stops paying, and a stated work bound.

**What binds.** On every near-pole edge, the term that binds is `s_u·Δt/h_u`, the azimuth, on the face whose pole the circle passes; on the tilted pair, both faces of the edge ask the same. The other face asks the uniform count of its own pole approach, if it has one (the r 0.01 ball's own face asks 1,600 against a local 15). At the closest approach, the speed bound equals the sampled `sup|u′|` (509.6 against 509.6 at d 1e-3; at d 1e-5, 5.10e4 against 3.22e4, where the pole-end lever is read loose). The uniform count is that peak times the whole span. Measured on 2·10⁵ samples, the local sum `Σ max(|Δu|/h_u, |Δv|/h_v)` asks:

| pose | uniform ask | local sum | graded (certified halving) |
|---|---|---|---|
| tilted, d 1e-3, δ 1e-1 | 7,145 | 15.9 | 66 |
| tilted, d 1e-3, δ 1e-2 | 22,638 | 50.2 | 164 |
| tilted, d 1e-5, δ 1e-1 / 1e-2 | 715,029 / 2,265,386 | 16.1 / 50.9 | 106 / 258 |
| beside 1e-5, δ 5e-3 | 62,825 | 61.0 | 238 |
| beside 1e-7, δ 5e-3 | 6,282,511 | 62.6 | 356 |
| (1, 0.8, 0), δ 1e-3 | 2,676 | 76.9 | 159 |

The local sum does not grow with `1/d`: the azimuth turns about 2π over the whole arc, whatever `d` is. The certified halving grows as `log(1/d)`, about 1.5 to 4.7 times the local sum. That last column is what a fix is measured against.

**What each route changes, by file and sentence.**

*(A) A schedule graded along the edge* (the prototype's shape). The theorem's premise does not change: `crates/mesh/README.md` `[mesh.sizing]`, *"A boundary chord spans at most one lattice step"* (the clearance bullet). Its sufficient form does change: *"a boundary's chord count is at least its image's speed along that axis times the parameter span, over the face's lattice step"* (the rim-chord bullet), which becomes a per-chord rule, the speed read over each chord's own piece of the span. What else moves:
- `chords.rs`' module doc: *"interior points are `carrier(t₀ + (t₁−t₀)·i/n)`"*, the counts' *"n ≥ ⌈s_u·Δt/h_u⌉"*, and the crease paragraph (*"the count is rounded up to a multiple of `m`"*). The joints become forced cuts at `t₀ + Δt·sub_arc_joint(k, m)`, the same expression, so `sweep::skin::segment_curve`'s knots still land bit for bit.
- `tighten` and `settle`: an ask becomes pieces, not a count.
- `trimmed::MAX_SPHERE_EDGE_CHORDS`' doc, the README's **work** bullet, `SphereTrimCause::ChordBudget`'s doc, and `types.rs`' driver note (*"asks a coarser δ when it reads `ChordBudget`"*): the budget retires, or becomes a bound on the halving's depth.

(a) Readers of a chord point's parameter. Swept for `params`, `sub_arc_joint`, `i as f64 / n` and `/ n as f64` in `crates/mesh/src`:
- the trimmed lane's polygon reads `chords.params` (`trimmed.rs`, `image.eval(ts[idx])`), so a graded schedule passes through it unchanged;
- the memo key folds the chord params (`memo.rs`, `chord_params`), so the digests move;
- the curved, planar and walk lanes read ids and positions only (`curved::tessellate_curved`, `planar.rs`, `walk.rs`);
- one test re-derives the uniform ask from the params' ends (`trimmed.rs`' speed-bound row, `let ask = …`, near `chords.params[&ek]`), and it would be re-spelled per piece.

No reader recomputes `t` from `i` but the minting loop. The blind spot: a reader that rebuilds the schedule from the carrier and a count by some other expression. None turned up outside the mesh crate; `Mesh` exposes no parameters.

(b) The other face pays the finer of the two schedules piece by piece. That is never more than today's uniform maximum: today it pays the uniform count of whichever face is near its pole, everywhere. A finer chord still spans at most one of its lattice steps, and a curved-lane rim already takes points its grid did not place whenever the other side's uniform count is higher.

(c) There is no chart change, so the certificate's argument is untouched.

*(B) A face-local sphere chart.* Readers of the stored `(u, v)` image:
- the chord rule (`FaceLattice::speeds`, `speed_bound` of the stored row);
- the trimmed lane's polygon (`image.eval` at the params);
- the sphere arm's singular-vertex and ring readers;
- the memo key.

Each would read a re-charted image: minted per face in the mesher, or re-stored on the face, which is the boolean re-chart PR 7602 retired. The sphere cell theorem (`sizing::sphere_grid_steps`) is rotation-invariant, so the certificate survives a rotated frame. But a face that is a ball less a cap has its antipode on the face, so "poles off the face" is "poles far from every boundary". With several loops in several directions, no frame need be far from all of them. And a cone's apex and a spindle's are geometry, not a chart choice, so (B) does not reach them; (A) does, by the same lever.

**Other arms with the same class** (a speed bound with a `1/lever` term, read as one supremum over a uniform schedule):

| arm | lever | class? |
|---|---|---|
| trimmed sphere | `ρ` from the pole axis, `1/d` | yes (this row), with a budget |
| trimmed cone (`Lever::Axis`) | `ρ` from the axis, `1/d` at the apex | yes, with no budget: `MAX_COUNT` only (`work/tesslane/a-cone-face-near-its-apex-meshes-an-edge-of-four-triangles.md`) |
| trimmed spindle | the axis meets the sheet at its apices | yes, at the apices |
| trimmed ring torus | `ρ ≥ R − r`, tube lever `r` | bounded ratio `(R + r)/(R − r)`: graded saves at most that factor |
| curved lane, sphere rows | iso images, speed (1, 0) / (0, 1) | no: constant speed, and graded is uniform there |
| spline arm (`SplineRows`) | a `General` image's hull, no lever | no `1/d`; graded saves the sup/mean ratio |

**Proposal (route A).**
1. `tighten` asks per side a set of pieces of the edge's span: halve while halving lowers the certified count (`speed_bound` read on each piece), down to a stated depth. Crease joints are forced cuts.
2. `settle` merges the sides into one schedule, the finest step per piece with the carrier's own step as a floor. `ChordPass.params` carries it, and both faces read it as today.
3. Chord points are minted at those parameters.
4. `MAX_SPHERE_EDGE_CHORDS` retires for a halving-depth bound. `ThroughPole` stays the refusal where no piece bounds.
5. The search's cost is bounded and measured; on nets the prototype was not.
6. The README rim-chord sentence and the module docs restate the per-chord rule.

What moves:
- every near-pole pinned row: `tilted_sphere_pair`'s two `ChordBudget` rows, `spheres_crossing_off_every_edge`'s want tables (1e-5 draws ×6; 1e-7 three Folds on this base);
- chord and triangle counts on every trimmed-arm face whose image speed varies along an edge (the (1, 0.8, 0) pair's edge falls from 2,678 points to 263);
- memo digests, `mesh` budget rows, and any render or golden of a sphere, cone or torus face trimmed by a tilted curve.

What still refuses:
- the 1e-7 unions' folds and the rod's δ 2e-2 folds, on this base, before PR 7573's fold point is merged here and re-taken;
- the tilted pair at d 1e-7, which is the boolean's (the lathe row above);
- an image through the pole (`ThroughPole`).

## Stage 2: the schedule graded along the edge (2026-12-05, TESSLANE, branch `tesslane/near-pole-circle`)

**What ships.** Each chord's image, on each face of the edge that reads a lattice, spans at most one lattice step on each chart axis, certified per piece of the edge from the image's speed bound over that piece (`crates/mesh/README.md` `[mesh.sizing]`; `chords::tighten`, `chords::Schedule`). The pieces are the least dyadic partition of each sub-arc of the span (`mesh/src/schedule.rs`): a cut is kept only where it asks strictly fewer chords, so an edge where no cut pays is one piece at `t₀ + Δt·i/n`. A piece is not cut where it asks at most `⌈9/8·floor⌉`, the floor being a lower bound on any partition's ask. The search asks at most `MAX_PIECE_ASKS` (2¹²) pieces per edge; the most any re-taken pose asked was 1,615. `trimmed::MAX_SPHERE_EDGE_CHORDS` and `SphereTrimCause::ChordBudget` are retired; `ThroughPole` stays; `sizing::MAX_COUNT` still bounds every edge. `geom_brep::Pcurve::speed_reader` reads a projected net's spans once per side.

On this branch's base (`24cb41990c5`, no fold point), release, uniform → graded:

| pose | uniform | graded |
|---|---|---|
| tilted pair, d 1e-3, δ 1e-2 | 22,640 pts / 24,279 tris, 0.12 s | 293 / 1,932, 8 ms |
| tilted pair, d 3e-4 … 1e-5, every δ 1e-1 … 1e-3 | `ChordBudget`, or up to 6.7 s | meshes, ≤ 0.15 s; d 1e-5 at δ 1e-1 folds |
| circle beside a pole, 1e-5 (and the trimmed face's) | 3 folds + 3 draws at 31,430 pts | draws ×6, ≤ 261 pts |
| circle beside a pole, 1e-7 | `ChordBudget` ×6 | 3 draws (217 pts) + 3 folds |
| r 1e-3 ball on the sphere | 16,001 pts, 2–3 s | 97 pts, ≤ 20 ms |
| (1, 0.8, 0) pair, δ 1e-3 | 2,678 pts | 261 pts |
| rod by the pole, gap 1e-6, δ 5e-3 … 2e-4 | 3,593 … 17,967 pts, 1.1 … 178 s | 231 … 1,095 pts, ≤ 0.37 s |
| rod gap 1e-6, δ 2e-2, both unions | meshes, 1,796 pts | folds |
| rod gap 1e-2 and −0.05 (the section far from the pole) | median 0.11 s a mesh | median 0.15 s, chords 149 → 104 at δ 2e-4 |
| cone ∪ ball whose circle passes d from the apex, d 1e-2 … 1e-5 | — | 29–40 pts at δ 2e-2, flat in d |

**The rod's fold at δ 2e-2** stands on three boundary points: the pole vertex, and each of the two arcs' chord points at their closest approach (u = π/2 and 3π/2, 7.7·10⁻⁴ m either side of the pole), which the halving lands exactly on the symmetric approach. The three are collinear in 3-D to 10⁻⁶ across the strip, so the triangle stands on its edge.

**With `origin/main` merged** (scratch, at `8c59af5f8e`, not committed), the fold point clears every fold above but the 1e-7 circle's three (beside the pole and on the trimmed face, each union and `a ∖ b`): the rod at gap 1e-6 and 1e-4, δ 2e-2, meshes (121 points, volume and outward winding pass), as do the ringed tube at δ 2e-2 and the tilted pair at d 1e-5, δ 1e-1.

**Rows** (`mesh`):
- `schedule`: the plateau, a flat profile, the exhausted budget, the switch (one chord under is cut, a tie is not), and the near-pole phase.
- `chords`: the side order; the log yardstick (+64 to +68 chords a decade of d, against the argued bound of 159); the circle's phase over sixteen spins (within a tenth, and a seam vertex on the approach halves it); the cone's apex; every chord within a step, and every crease joint a chord point.
- Mutants caught: a tie that cuts, never cutting, the whole span's bound read on every piece, the budget off by one, and a crease joint one ulp off.
- The other face of a circle can pass its own pole (the r 0.01 ball's face asked 1,600 uniform), and the same halving grades it.

**Spindle**: no boolean builds a ball beside a lemon's apex today (`CurvedPairUnsupported`, sphere × spindle), so the class is not reached there. The cone's is.

## On PR 8033's head (merged at `06c254b763`, carrying main `56e1786ff69`)

- **Folds.** Only the 1e-7 circle's six cells fold (beside the pole and on the trimmed face; each union and `a ∖ b`). These still mesh, passing volume and outward winding: the tilted pair at d 1e-5, δ 1e-1; the ringed tube at δ 2e-2; and the rod by the pole at gap 1e-4 and 1e-6, δ 2e-2. Every other probed cell meshes too: 52 sphere cells and 105 rod, tube and cone cells.
- **Nets.** The rod at gap 1e-2 and −0.05 meshes in 0.095 to 0.27 s (median 0.169 s), and at gap 1e-6 in 0.16 to 0.25 s.
- **PR 7573's pair trigger**, over `sweep`'s 72 meshing modules (241 tests whose meshes both runs read): trigger on 7,567,798 triangles, off 7,557,508, so the trigger adds 10,290 (0.14 %) where it added 413,416 (4.9 %) on main. Six tests move with it:
  - the two lens rows: 28,720 → 31,364 and 28,516 → 31,096, where they were 189,772 → 433,656 and 132,172 → 301,672;
  - `snowman::a_cap_thinner_than_delta_encloses_its_volume`: its own witness, 12 → 3,604, and it fails with the trigger off;
  - three more, by 32 to 1,214 each.

## The review's fix pass (2026-12-05, PR 8331)

The review found three MAJORs and five MINORs; the fix list (`briefs/PR-8331-fix-list.md` on `tesslane/review-brief-ruled`) is built on this branch with main merged (PRs 8033 and 7615 in).
- **Corrections to stage 2 above.**
  - "The most any re-taken pose asked was 1,615" is false: the tilted pair at fine δ reached the search's cap, depth first.
  - "The least dyadic partition" was false while a 9/8 prune slack stood.
  - "No edge is finer than the uniform schedule" was false by one chord on a whole circle whose `2π·n/2π` rounds above `n` (the sheave's radius-1.6 circles at δ 5e-2: 14 for 13).
- **The search** cuts the piece of greatest count first over one frontier of every sub-arc, a half asks at most half its piece, and the prune is the floor's own ceiling. Retiring the slack costs 4 % more asks over `mesh` whole and `sweep`'s meshing modules (213,838 → 222,306) for 25 chords of 21.3 million. So a finished search is the least dyadic partition under the pieces' asks. The tilted pair at d 1e-6, δ 1e-4 reaches the cap at 4,095 asks and leaves the finished search's schedule (4,141 asks).
- **The fold budget is 32**, and a refusal mid-cure is the fold's. This is a cover; the plane is `work/tesslane/the-sphere-arm-triangulates-in-one-affine-image-of-its-chart.md`, which carries the rounds measured and the cells that still fold.
- **What still refuses** on this head: the circle 1e-7 from the pole at δ 5e-2, 2e-2 and 5e-3 under each union and `a ∖ b` (`FoldedTriangle`); `ThroughPole`; the tilted pair at d 1e-7 (the union's own refusal).
- **On the push's head** (main merged again at `23b86d3d7f`): `mesh` whole 614/614 at ε 1e-9 with the slow set, `sweep`'s two touched files 30/30, `geom-brep`'s speed rows 46/46. The measurements above were taken with main at `ef8ec2442a`.

## Closed (2026-12-07, PR 8331)

A rim chord's count is stated per chord, and the chord pass grades its schedule along the edge (`mesh::schedule`), so a circle beside a sphere's pole meshes at a count that grows as the log of its distance from the pole and not as its inverse. What is left, each on its own row:

- The fold budget of 32 rounds is a cover; the cure is `the-sphere-arm-triangulates-in-one-affine-image-of-its-chart`. The circle 1e-7 from the pole still refuses `FoldedTriangle` at some δ.
- The join's split refuses a point that is a vertex the patch holds, where a cure is possible and no body through a public door was found to need one: `a-split-point-on-its-own-triangles-apex-refuses-where-a-cure-is-possible`; and `a-split-point-1e-13-from-a-held-vertex-is-minted-as-a-second-vertex`.
- The search's cost on spline-section images: `the-chord-schedules-search-costs-near-half-a-small-bodys-meshing-call`. The two spellings of the step-to-count rule: `chords-axis-count-and-sizings-ceil-count-are-two-spellings-of-one-count`.
- At ε 1e-9 the boolean refuses the d 1e-4 tilted pair and the circle 1e-5 from the pole (SPLICE's `a-sphere-section-edge-within-the-band-of-its-partner-refuses-its-departure`, ruled right there); the rows pin that refusal and their meshing at those two poses is read at no ε until it builds again.
