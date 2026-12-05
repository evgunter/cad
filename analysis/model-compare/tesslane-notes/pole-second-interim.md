TESSLANE near-pole-circle: SECOND INTERIM. The rule is in code; the stage-1 tables are re-taken on it. Branch tesslane/near-pole-circle, head 07c67b2a88 (pushed). Still on 24cb41990c5's tree; no merge yet.

THE SCHEDULE (mesh/src/schedule.rs, chords.rs tighten → Schedule::of)
- What a piece [a, b] asks: the max over the edge's lattice-reading sides of ⌈max(s_u·ℓ/h_u, s_v·ℓ/h_v)⌉, with (s_u, s_v) the side's speed bound over THAT piece, and the carrier's share ⌈ℓ·n/Δt⌉ (n is the sagitta count or the short-loop floor).
- The edge's pieces: the least dyadic partition (midpoint cuts) of each sub-arc. Crease joints are forced cuts at t₀ + Δt·sub_arc_joint(k, m), the same expression as today.
- Fallback: wherever the least partition is not strictly fewer chords than today's uniform settled count, the schedule IS today's uniform schedule, bit for bit. So no edge is finer than today, by construction, and most edges' points do not move.
- The search is exact (condition 7). A piece is pruned only where no partition can ask less: count ≤ max(2, ⌈floor⌉).
  - The floor is additive: the chart displacement |Δu|/h, |Δv|/h for an image whose bound reads the span (projected, spiric, general); s·ℓ/h for one whose bound is span-free (harmonic, iso, arc rim, focal); the carrier's share.
  - Plateau: a cut is kept when the halves' BEST partitions ask less, not the halves themselves. A row pins an extremum on the first midpoint, where c(L) + c(R) ≥ c, and the search cuts through to the least partition.
- Work (condition 8): MAX_PIECE_ASKS = 2¹² asks per edge, counted, not clocked. A cut asks both halves before either recurses, and only while two asks remain, so the count never passes it. On exhaustion, uncut pieces keep their own count: a sound, finer-than-least schedule, never a refusal. A row reaches it.
- Max asks on any edge of the re-taken poses: 1,615 of 4,096.
- Retired: MAX_SPHERE_EDGE_CHORDS, AnalyticRow::chord_budget, SphereTrimCause::ChordBudget (no longer a chord budget, so the name went; ThroughPole stays; sizing::MAX_COUNT still bounds every edge's total). README [mesh.sizing]'s rim-chord bullet and chords.rs' module doc are restated per chord. The premise sentence is untouched.
- geom-brep: Pcurve::speed_reader / SpeedReader::bound, bit-for-bit Pcurve::speed_bound (a row on every chart). It reads a projected net's span_speed_upper_bounds once per side, not per piece: that was the 10–20 ms per ask behind the stage-1 net times.

THREE COUNT COLUMNS on the edge that binds (uniform today / local sum, stage 1 / graded now)
- tilted, d 1e-3, δ 1e-2: 22,639 / 50 / 292 (327 asks)
- tilted, d 1e-5, δ 1e-2: 2,265,386 / 51 / 480
- beside 1e-5, δ 5e-3: 62,825 / 61 / 260 (291 asks)
- beside 1e-7, δ 5e-3: 6,282,511 / 63 / 378 (427 asks)
- (1, 0.8, 0), δ 1e-3: 2,676 / 77 / 260
- rod, gap 1e-6, δ 5e-3: 3,592 points / – / 231
Graded runs above stage 1's per-side estimate (292 against 164) because both faces and the carrier are maxed per piece. It still grows as log(1/d).

TIMES (release, wall per mesh; uniform → graded)
- tilted pair, every d ≤ 3e-4: 0.12–6.7 s (or ChordBudget) → 4–130 ms.
- beside / trimmed 1e-5: 2.3–4.6 s → ≤ 40 ms.
- r 1e-3 ball: 2–3 s → ≤ 20 ms.
- ringed tube: ≤ 0.09 s → ≤ 0.05 s.
- rod gap 1e-6: 0.25–3.1 s, 29 s and 178 s at δ 2e-4 → 0.23–0.37 s.
- SLOWER, owed (condition 9): rod gap 1e-2 and −0.05, where the section is far from the pole: 0.08–0.19 s → 0.16–0.38 s, about +0.1–0.2 s per mesh. Cause: each net ask still restricts the net per piece (part_stretches, hull levers) over 11–63 asks per edge, for a 15 → 12 or 149 → 104 saving. Next: tighten this (skip pieces whose gain bound is below a chord), and time the spline_section_trims rows against the fast-set bar.

WHAT REFUSES NOW (no ChordBudget anywhere)
- tilted d 1e-5, δ 1e-1: FoldedTriangle (uniform: ChordBudget).
- beside / trimmed 1e-7: Folds ×3 (a∪b, b∪a, a∖b); the other 3 draw (uniform: ChordBudget ×6).
- ringed tube δ 2e-2: Folds ×2, unchanged.
- rod gap 1e-4 δ 2e-2: Folds ×2, unchanged.
- rod gap 1e-6 δ 2e-2: Folds ×2, NEW: uniform meshed there (1,796 points). Condition 12 is open: explanation owed.
- tilted d 1e-7: the boolean's own refusal, unchanged.
- Everything else meshes, and passes check_mesh + volume + outward winding (every probed cell).

PINNED ROWS, re-baselined in the commit
- tilted_sphere_pair::a_section_passing_near_a_pole_or_through_it_builds: 1e-4, 1e-5 (and 3e-4) now mesh at δ 1e-2, checked for volume and outward winding.
- spheres_crossing a_circle_beside…: 1e-5 → draws ×6; 1e-7 → Folds ×3 + Draws ×3.
- spheres_crossing a_trimmed_face_cut…: 1e-5 → draws ×6; 1e-7 → Folds ×3 + Draws ×3.
- sweep tilted_sphere_pair + spheres_crossing: 29/29 pass. mesh lib all pass; chords' arms row now checks every chord's chart step ≤ h, n ≤ the uniform count, and every joint a chord point.
- Unrelated red seen locally: geom-brep curve_pair::pose::window::oracle::a_window_reading_the_dense_distance_contradicts_is_pinned_red (not my files; not yet checked against the base).

NEXT, unless you say stop: the net timing; rows for conditions 2–6, 11 (cone and spindle apex), 12; mutants; the full corpus "never finer" search; what moves (13).
