# Re-read r1 — PR 9147 at `900679ed`, rulings 1, 2, 3 and 5

**Verdict: APPROVE-WITH-FIXES.** Rulings 1, 2 and 5 hold. Ruling 3 holds for soundness, but its threshold refuses parts that stand inside the box (E1). One new guarantee is unpinned (E2).

Rows, oracle, rounding measurement and mutants are on `scalar/review-composite-r1` @ `4ad67eee61`.

## Findings

**E1 — MINOR, DEMONSTRATED. The per-coordinate sum overstates `L`; the 600 m refusal is not owed.**
- Measured (`rounding.py`): the residual's f64 value against its exact value at 60 parameters about the root, plane / cylinder / sphere fixtures, degrees 2–9.
  - 40 fixtures stand in the box by each coordinate (`max(|Pᵢ|, |Oᵢ|) ≤ 1000`) yet past it by the sum. Their worst error is 2.85 units of `u·box`. The admission floor is 16.
  - Over every in-box fixture the worst is 3.16 units of `u·box`, 5.2 of `u·max(|Pᵢ|, |Oᵢ|)`.
- The sum is not a property of the geometry. The PR's own 1 km cylinder (axis at (−1000, 0, 0), wall through the origin) refuses `Meter { posed }` at f64; my tilted 1 km cylinder through a point beside the origin, and the 1 km sphere, are admitted as band brackets.
- With `L` as the per-coordinate larger, `max_i max(|Pᵢ|, |Oᵢ|)` joined with the form's constants (mutant p6):
  - only `the_shallow_fixtures_hold_the_models_root` reds, the row that pins the 1 km cylinders' refusal;
  - my 937-fixture dump at ε 1e-9, 1e-12 and 2e-13 has zero band brackets missing the exact root, and the worst steep miss is 0.81 of `u·L÷s`;
  - 864 band and 925 steep brackets answer at 1e-12, against 780 and 877 at the head.
- So: the refusal is wrong as a reading of what the numbers carry. `P − O` rounds at its operands' sizes, not their sum. `L` should be the larger per coordinate; data past the box by any one coordinate still refuses.

**E2 — MINOR, DEMONSTRATED (mutant green). A joined bracket's reach is unpinned.** Forcing the reach to zero where `joined` is set: 515/515 green. The from-below assertion covers `Closing::Band` only.

**E3 — NOTE, DEMONSTRATED. Joined shallow meetings almost always refuse.** In my scan of the joined cubic (720 cases per ε), where the zero is in the face and the start outside it: 25 place, 335 refuse at ε 1e-9. Where the start stands 50 escalations inside the face: 29 read the vertex, 91 refuse. The refusal is right by the ruling (the bracket runs from the span end, so it never stands inside the span), and it is `InvalidInput { operand: B }`, which lays the kernel's limit on the operand. That mapping predates this pass.

**E4 — NOTE, BY-INSPECTION. The equivalent-mutant argument is right for what the walk mints, and one sentence of it is not.**
- A sign `decide` reads past the band is the f64 value's sign, so `prove` agrees; the mutant differs only at an end within the band, which a walk-minted `Band` bracket never has. Green here too (515/515).
- "Decided past the band … is the exact sign" is false as written; ruling 3 exists because it is not.
- No scalar tells them apart today: `Interval` mints no `Band`, and a dual reads the value channel. A row could, with a stated `Band` bracket whose end reads within the band, as `the_door_refuses_a_composite_bracket_with_no_sign_change` does for `Proved`. There is no test constructor for one.

**E5 — NOTE, DEMONSTRATED, outside the four rulings.** At ε 2e-13 three `ulp-start torus` fixtures refuse with a point window `(end, end)` (`spline_composite_end_stretch`) while the exact root stands 2.4 bands inside the span. Same at `ad27299cd`; `past_the_end`'s window, not this pass's.

## The four rulings

1. **The near end — held.**
   - `r1_no_start_slope_or_offset_of_the_joined_cubic_loses_its_pierce`: 8 offsets × 6 starts × 5 slopes × 3 heights, at ε 1e-6, 1e-9 and 1e-12. No `NoInterior` where the zero is in the face and the start outside; no pierce where the zero is outside; every pierce at the oracle's zero.
   - The offset row: `y = 0` reads `Pierce … In`; `y ≥ 1` refuse typed. That refusal is right: the bracket runs from the start, 18Kε outside the edge, past the zero, so it straddles the edge.
   - In the geom-brep dump the `Joined → End` moves are undone: 99 f64 fixtures at 1e-9 and 74 at 1e-12 read `Joined` again.
   - Six joined brackets per ε miss the exact root by 0.0005 band (at ε 1e-9): the root stands a few floats past the span's end, where the form and the residual part by rounding.
   - Pinning: I did not run a mutant that restores `End`; the offset row and my scan would red on it by construction.
2. **The knot — held.**
   - No root in my dumps is read by no meeting and held by no window, at ε 1e-9 and 1e-12 (the three at 2e-13 are E5).
   - The knot arm sets its window to `(before.a, piece.b)` before its first `?` (`walk.rs:332`); the body's list of `?`s matches the code.
   - Window left at the one piece: `a_knot_arm_that_refuses_windows_both_pieces` reds.
   - Knot crossings that refused `Touch` at `ad27299cd` are placed (4 at 1e-9, 5 at 1e-12).
3. **Past the box — held for soundness; threshold falsified (E1).**
   - Every 10⁵ m and 10⁶ m fixture refuses at f64. Zero band brackets miss their root at any ε.
   - The refusal removed: `numbers_past_the_box_read_no_pose` and two more rows red.
4. **Unpinned guarantees — held for the two rows; E2 is new.**
   - `L` without its origin term: `the_shallow_fixtures_hold_the_models_root` reds.
   - A `Band` reach of zero: that row and `a_crossings_bracket_encloses_the_models_root` red.
   - The door proving a band bracket: green, equivalent for walk-minted brackets (E4).

## Style
Exercised Q1, Q3, Q6.
- **Q3, sure.** The reach-from-below pin stops at `Band` (E2).
- **Q6, likely.** The sum for `L` is disclosed as a finding to weigh; it is a narrowing, and the measurement says it is not needed.
- **Q1, unsure.** `Closing` now has three cases and the door a matching private `Read` enum of the same three (`certify.rs:3215-3219`): two spellings of one thing.

## Executed
Build at `900679ed`; the scan row at three ε; my probe at ε 1e-9, 1e-12 and 2e-13 with the exact oracle; comparisons against `ad27299cd` and the first head; the rounding measurement; seven mutants over 515 rows (geom-brep and topo); a dump under `L` as the larger. Not executed: the fast set, the full suites per ε, the tour, the gates, the PR's report comment (I read the body only).

## Deviations
- `L` per coordinate as a sum (disclosed): E1.
- Nothing read of the other label's branch, `analysis/` or `scalar/orchestrator`. The fix list I was told to read carries the other label's delta report verbatim.
