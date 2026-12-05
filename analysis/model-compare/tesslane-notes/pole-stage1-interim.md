TESSLANE near-pole-circle: stage-1 interim. Branch tesslane/near-pole-circle, head e0a82d63f4 (pushed). The full tables are in the row file's new last section, "Stage 1: where the count comes from" (work/tesslane/a-tilted-circle-near-a-sphere-pole-refuses-at-the-sphere-arm.md). Base: PR 8033's 24cb41990c5. It has no PR 7573 fold point and no PR 7615 sizing. Nothing is merged yet.

WHERE THE COUNT COMES FROM
- The term that binds is s_u·Δt/h_u, the azimuth, on the face whose chart pole the arc passes. On the tilted pair both faces of the edge ask the same. In the crossing poses, the r 0.01 ball's own face asks 1,600 (its own pole is 5e-3 rad off the circle) against the unit ball face's 62,825.
- The bound is tight at the closest approach: 509.6 against a sampled 509.6 at d 1e-3. At d 1e-5 it reads 5.10e4 against 3.22e4, the pole-end lever read loose.
- Uniform ask against the local sum Σmax(|Δu|/h_u, |Δv|/h_v) against a certified halving schedule:
  - tilted, d 1e-3, δ 1e-2: 22,638 / 50 / 164
  - tilted, d 1e-5, δ 1e-2: 2,265,386 / 51 / 258
  - beside 1e-7, δ 5e-3: 6,282,511 / 63 / 356
- The local sum does not grow with 1/d: the azimuth turns about 2π over the whole arc whatever d is. The certified halving grows as log(1/d). That last column is the yardstick.

MEASURED (release; uniform on this tree → a throwaway graded prototype: env-gated, not committed, diff kept in my scratch)
- Tilted pair: every ChordBudget cell from d 1e-3 to 1e-5 at δ 1e-1..1e-3 meshes graded.
  - d 1e-3, δ 1e-2: 22,640 pts / 24,279 tris → 293 / 1,932.
  - d 3e-4, δ 1e-1: 6.7 s → 4 ms.
  - Left refusing: d 1e-5 at δ 1e-1 folds.
  - d 1e-7: the union itself refuses (ResultInvalid, AzimuthPeriod; the lathe row), which is not the mesher's.
- spheres_crossing, δ 5e-3:
  - 1e-5 poses: 3 Folds + 3 draws at 31,430 pts / 94,281 tris → draws ×6, ≤ 261 pts.
  - 1e-7 poses: ChordBudget ×6 → 3 draws + 3 Folds (a∪b, b∪a, a∖b).
  - r 1e-3 ball: 16,001 pts, 2–3 s → 97 pts, ≤ 13 ms.
- Ringed tube: δ 2e-2 folds either way (main's fold point cures it per the row); finer δ 1,271 → 141 pts.
- Rod by the pole (spline sections): gap 1e-6, δ 5e-3: 3,593 → 233 pts. Graded folds at δ 2e-2, where uniform meshed. Uniform at δ 2e-4: 29 s, and A∖B 178 s.
- Checks: every graded cell that meshes passes check_mesh and the lane's certificate. The 32 in sweep's poses also pass assert_meshed_geometry (volume, outward).
- CAVEAT: on spline nets the prototype's halving search is slow, 2–35 s against 0.1–0.3 s uniform, because speed_bound restricts the net per piece. A shipped schedule needs a halving that stops when it stops paying, plus a stated work bound.

ROUTES (contract text, by file; full in the row)
(A) A schedule graded along the edge.
- The theorem's premise is kept verbatim: README [mesh.sizing], "A boundary chord spans at most one lattice step".
- Changed: the rim-chord bullet's "chord count is at least its image's speed … times the parameter span, over the face's lattice step" becomes a per-chord rule. Also chords.rs' module doc ("interior points are carrier(t₀+(t₁−t₀)·i/n)", "n ≥ ⌈s·Δt/h⌉", the crease "multiple of m" paragraph), tighten/settle, MAX_SPHERE_EDGE_CHORDS' doc + README work bullet + ChordBudget doc + types.rs driver note.
- Crease joints become forced cuts at the same sub_arc_joint expression, so skin's knots still land bit for bit.
- Readers of a chord point's parameter, swept (params / sub_arc_joint / i as f64 / n):
  - the trimmed polygon reads chords.params (passes through);
  - the memo key folds chord_params (digests move);
  - the curved, planar and walk lanes read ids and positions only;
  - one trimmed.rs test re-derives the uniform ask.
  Blind spot: a reader rebuilding the schedule by another expression. None found; Mesh exposes no params.
- The other face pays the finer schedule piece by piece, never more than today's uniform max.
- No chart change, so the certificate is untouched.
(B) A face-local chart.
- It re-charts every reader of the stored (u,v) row: speeds, polygon, singular and ring readers, memo. That is the re-chart PR 7602 retired, moved into the mesher.
- The sphere cell theorem is rotation-invariant, so the certificate survives.
- But a ball-less-cap face has its antipode on the face, so the condition is "poles far from every boundary", which several loops can defeat.
- Cone and spindle apices are geometry, not a chart choice: B misses them, and A reaches them.

OTHER ARMS (table in the row)
- Same 1/lever class: the cone (no budget, MAX_COUNT only) and the spindle at its apices.
- Ring torus: bounded ratio (R+r)/(R−r).
- Curved-lane sphere rows: none (constant iso speed).
- Spline arm: no 1/d term; graded saves only the sup/mean ratio.

PROPOSAL (A)
1. tighten asks per side the pieces of the span, halving while that lowers the certified count, down to a stated depth; crease joints are forced cuts.
2. settle merges both sides: the finest step per piece, with the carrier's own step as a floor.
3. ChordPass.params carries the schedule, and points are minted at it; both faces read it as today.
4. MAX_SPHERE_EDGE_CHORDS retires for a halving-depth bound; ThroughPole stays.
5. The search's cost on nets is bounded and measured.
6. The README rim-chord sentence and chords.rs' docs restate the per-chord rule.
Moves: every near-pole pinned want table (tilted_sphere_pair's two ChordBudget rows; spheres_crossing 1e-5 → draws ×6), chord and triangle counts on any trimmed-arm face whose image speed varies along an edge (the (1, 0.8, 0) pair: 2,678 → 263 pts at δ 1e-3), memo digests, mesh budget rows, any render or golden of a sphere, cone or torus face cut by a tilted curve.
Still refusing:
- the 1e-7 unions' folds and the rod's δ 2e-2 fold, until the fold point is merged and re-taken;
- the tilted pair at 1e-7 (the boolean's own refusal);
- ThroughPole.

Your ruling: whether the rim-chord bullet's change from a count to a per-chord rule (README [mesh.sizing]) is a design question for Ev. The premise the theorem reads does not change. Stopping until you answer. Uncommitted probe instrumentation is still in my worktree.
