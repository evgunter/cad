(lattice-node-out) Consolidated items 1–3 built, with the pipe and cell A. Probe: new `lane_div2.rs` (`LANE_DIV2=1`, with `LANE_COLS=1 LANE_NOGUARD_SEAM=1`; ends variant `LANE_DIV_ENDS=face|run`), committed with this report. Removal off throughout.

As built (TRACED in my own code; nothing here is a reading of the kernel):
1. n = max over the run of every face's lattice count over a full turn on u (`AnalyticRow::axis_count(U, 2π, arm_steps(row, δ).0)`, after the angular cap) and every rim edge's carrier ask (`sizing::turn_count(2π, sagitta_step(δ, circle_radius))`). Every analytic face on a rim edge is in the run, so "every side" is covered by those two. A planar cap on the edge asks nothing of its own (`chords::rule_sides` reads only chart-lane faces); its circle's step is the carrier's.
2. Floors: a rim whose own count exceeds both its step ask over its span (carrier share, each face's lattice over the span) and what the division gives keeps its own interior points as extra lines on every face holding it (the end treatment). Logged as SHORT … floor, and the step-short ones as SHORT … step.
3. Laid once in space: each face's columns are the division (offset by the face's phase) ∪ its extras, clustered where |Δu| × the face's smallest rim radius ≤ `cert::rounding_allowance(face scale)`. A cluster's value is the u-holding edge's held u where an end there is joined by one, else the least u. Each rim edge takes every holding face's columns, mapped into its chart; a point within the same allowance IN SPACE of the rim's own end is not laid (the end serves); two laid points within it of each other are laid once.
   - Origin walk: from the run's face of least key, depth-first over shared rims, offsets read at each shared rim's first parameter. Every face reached twice is checked: a disagreement over the fold read's bound is counted (`route_disagree`).

THE NOTCHED PIPE: green under plain, (c) and (b), by the laid-once rule, the variant unchanged. In the body meshing that reaches the π/2 pair: one column cluster merged (8v1's start one ulp below π/2 and 18v1's end at π/2, one line), and one end served. route_disagree = 0 on the pipe.
The seam-weld row: green under all three.

CELL A (built, no existing split needed): a torus revolved from FOUR quarter-arcs, (1, −r) → (1 − r, 0) → (1, r) → (1 + r, 0), bulge tan(π/8). Its inner half is two faces, split along the inner equator (v 180° on this chart). Less the brick x ∈ (c, 2), y ∈ (0.3r, 2), z ∈ (−2, 2). Tubes 0.05 and 0.02. c = cos 22.5° (the cut circle's end mid-step), and c = ρ·cos 22.5° (the y = 0.3r arc's end mid-step). δ 1e9 and 1. n = 8 everywhere, set by the lattice.
- PLAIN arm: all 8 runs FOLD, on face 2v5, the inner quarter v 180°–270° the brick cuts (18–19 fold rounds).
  - First fold (r 0.05, c cos 22.5°): B2 (−360°, 270°) and B33 (−45°, 270°), consecutive chord points of the uncut circle rim 8v1 (one 45° chord), with B10 (−24.375°, 224.427°), the END VERTEX of the y = const arc 23v1 at the section x = c.
  - Boundary-only: no lattice node, and no line through −24.375°.
- (c) ends on own face: 2v5 now meshes. All 8 runs FOLD instead on face 3v1, the OUTER quarter v 0°–90°, ACROSS the shared rim 6v1 (20–31 fold rounds).
  - First fold: B45 (339.599°, 90°) and B44 (337.500°, 90°), two chord points on the shared rim 6v1 that (c) IMPORTED from the cut faces' ends (6v1 carries 20.401, 22.5, …, 337.5, 339.599), with B11 (0°, 45°), a point of the seam ruling 1v1.
  - 3v1 has no line at 337.5° or 339.6° (its columns are the 45° multiples), by construction of (c).
- (b) ends across the run: all 8 runs MESH (222 triangles at r 0.05, 218 at r 0.02). One fold round on 1v11 (outer lower quarter), no corrections.
- By the designers' decision rule ("(c) stands unless it folds a face ACROSS a shared rim where (b) does not"): (c) folds 3v1 across 6v1 and (b) does not. On this cell the rule selects (b).

Next: the ci set and pole map under plain / (c) / (b) on DIV2, with the 60 split (step-short / floor-short) from the SHORT log, route_disagree counts, the shortest pieces and the laid-once sites. Then the spindle face, the odd-n control, D (the one-rim ends), B and C, and `repeat_columns`' one cell.
