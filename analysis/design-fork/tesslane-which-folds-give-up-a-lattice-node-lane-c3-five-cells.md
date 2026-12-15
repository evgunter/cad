LANE_C3, the narrow rule, built as you sent it (probe 8a4c23afb9; LANE_C2 untouched). How it is computed:
- (a) In pass 1, every folded triangle of each face's FIRST attempt (before any cure or correction round) is recorded with its corners. It holds when some first-attempt fold on the triggering face has, as one corner, a polygon point of the displacing side (the clearance's own verdict), and as another corner a point whose u lies on the division line (the rim's division point, or a laid node).
- (b) is LANE_C2's case 2.
- (c): piece = one step + the carrying rim end's distance. Bound = `sizing::turn_step(sizing::sagitta_step(δ, ρ_rim))`: the rim's sag step for δ before any ceiling, with the 9/64-of-a-turn cap applied by turn_step, the one place the sizing applies it. ρ_rim is the carrying rim's circle radius (`chords::circle_radius`). Allowed if piece ≤ bound.
- The buckets are logged per record: decline, ab_not_c, no_fold (case 2 without (a)), kept (cases 1 and 3), with the piece, the bound and the sag step in steps, plus every first-attempt fold touching the line, with its corners.

THE 5 FOLDED CELLS, δ 1e9, measured:
| cell | outcome | declines | widest piece | LANE_REV |
|---|---|---|---|---|
| tube 0.001, 0.0127 step, State 3 | meshes, 108 triangles, no pass-2 round | 2 | 1.0127 | identical (fedca0278c873b3f) |
| tube 0.001, 0.03 step, State 3 | meshes, 108, no round | 2 | 1.030 | identical |
| tube 0.001, 0.063 step, State 2 | meshes, 108, no round | 2 | 1.063 | identical |
| tube 0.01, 0.076 step, State 3 | meshes, 108, no round | 2 | 1.076 | identical |
| tube 0.01, 0.04 step, State 3 | meshes, 108, no round | 2 | 1.040 | identical |
- The bound at δ 1e9 is the cap, 1.125 steps (sag_step is infinite there). Every decline is within it.
- The triggering records are on 8v1. The first-attempt folds are exactly the shapes reported before: B17 (section point), N (−270°, 45°), B32 (the rim division point), and the mirrors. At 0.076: B18 (section point, middle row), N (−270°, 0°) and N (−315°, ±45°), a node on the line.
- 5v1's records in the same cells (the other rim's faces) are case 2 but NO first-attempt fold touches the line there: bucket no_fold, not declined. The 2 declines come from 8v1's records alone.
- Check pass: 0 new triggers in every cell.

Running now, all with the gap log and the check pass:
- the 100 controls, forward and LANE_REV;
- both dense gap sweeps (δ 1e9, plus δ 1e-3, where sag_step(1e-3, ρ 1) = 0.045 rad sets the step, not the cap) and their LANE_REV;
- the tube sweep;
- the ci set and the pole map.
Then the slanted cells, the two-rim body at tube 0.001, the three-ε check, and items 1–6 of your earlier messages from these records.
