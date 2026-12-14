Second delta read of PR 9147 at 900679ed4 (rulings 1, 2, 3, 5). Rows: `<rows branch>` @ `<sha>`.

**Verdict: APPROVE-WITH-FIXES.**

Rulings 1, 2 and 5 hold. Ruling 3 holds on soundness, but its threshold is over-strict: `L` adds the part's and the origin's coordinates even when they cancel. I measured a tighter `L` that keeps every row green.

## Findings

1. **MINOR, DEMONSTRATED. `L`'s per-coordinate sum overstates the residual's magnitudes, so in-box parts refuse.**
   - `lever_length` (`walk.rs:981`) reads `|Pᵢ| + |Oᵢ|`. The chain's coordinate is `Pᵢ − Oᵢ`, whose size is at most `max(|Pᵢ|, |Oᵢ|, |Pᵢ − Oᵢ|)`.
   - Demonstration: a degree-5 line 610 m out in `x`, crossing a plane, a 5 m cylinder and a 5 m sphere at sine 1e-2, each with its chart origin beside the part. At this head all three refuse `Meter{spline_composite_posed}`.
   - With `L_i = max(|lo|, |hi|, |Oᵢ|, |lo − Oᵢ|, |hi − Oᵢ|)` all three are answered, and every `enclosure_rows` row stays green, including `numbers_past_the_box_read_no_pose` and the six-fixture row: the 1 km cylinders still refuse, since `|P − O|` ≈ 1000 + r.
   - Exact oracle on 131 fixtures (parts 600–950 m out, origins beside them, planes, cylinders and spheres of 5–45 m, degree 5, sines 0.9 to 1e-4, ε 1e-9 and 1e-12), read with the `max` form:
     - 84 to 92 band brackets, 0 misses;
     - 45 steep brackets, worst miss 1.71 · u·(|P| + |O| + r) ÷ s, against 16;
     - no Interval miss.
   - Row: `a_part_beside_its_chart_origin_inside_the_box_is_answered`, red at 900679ed4.
   - At (480, 360, 0), where each coordinate's sum stays under 1000, the same parts are not refused. The sum instead turns a sine-0.9 crossing shallow (L ÷ s ≈ 1067), with a 2·10⁻⁸ m band bracket where the max form gives an adjacent-float one.
2. **MINOR, DEMONSTRATED. A joined shallow bracket can never read `Inside`, so a crossing the bracket does decide still refuses.**
   - `walk_joined` (`face_reading.rs:897`) needs `inside(lo) && inside(hi)`. For `Closing::Joined`, `lo` is the span end, which `place_param` never reads `Inside`.
   - Probe: the other review's cubic and brick, start 30Kε inside the face and the root 50Kε inside. At y = 0 (steep) it reads `NoInterior`, the end vertex's, as SPLICE's "started inside the face" convention says. At y = 1, 3, 100 and 450 it refuses `RUN_ACROSS_THE_TRIM`, although every candidate lies inside the face.
   - With a slope ×30: start 1.33Kε inside, root 2Kε inside, the same refusal at every y including 0.
   - This is honest but over-refusing. The ruling's "Pierce … In where the whole bracket decides" is never reached for a joined bracket, only for Interval's proved ones.
   - The refusal surfaces as `BooleanError::InvalidInput { operand: B }`, which blames the input. That mapping predates this pass.
3. **NOTE, DEMONSTRATED. The door proving instead of deciding a band bracket's ends is equivalent in practice.** A 1203-fixture scan of span starts within ±2·10⁻¹³·L of the plane (sines 1e-2 and 1e-4, at 0.5 m and 300 m) gives identical door outcomes under the mutant: 600 joined, 136 end, all Ok. The body's argument is right at f64. The one case a row could tell apart, form and residual parting in sign at the end, did not occur. Interval never mints `Band` or `Joined`.

## Rulings

1. **Held.**
   - Scan of the other review's fixture: offsets y ∈ {0, 0.3, 1, 3, 100, 450}, roots from 50Kε outside the edge to 2000Kε inside, two slopes, ε 1e-9.
   - No silent loss. Every `NoInterior` is either a root off the face with the start off it, or a start inside the face (the vertex's meeting).
   - No pierce on an undecided side: every `Pierce` is steep, at y ≤ 0.3, with the root within [−0.5ε, 2Kε].
   - Everything else refuses typed: `RUN_ACROSS_THE_TRIM`, or `Escalated(OnEdge)` with margin 1.25e-9.
   - the other review's y ≥ 1 refusal is right, since the joined bracket runs from the start (18Kε outside) across the edge. Finding 2 is the over-refusal beside it.
   - Not run: the new steep/shallow pair and the offset twins.
2. **Held.**
   - My knot fixtures are all placed, including the one that was lost (sine 1e-3, δ = −0.2 band, ε 1e-9; and sine 1e-5 at 1e-12).
   - The knot arm sets `window` to `(before.a, piece.b)` before its first `?`, and `sup_speed`, both `shallow` calls and `closed` window both pieces.
   - The near-end, `cut` and slope-pose `?`s read one piece and window it.
   - A piece left `open` is windowed by the next `(Past, Near)` arm or at the walk's end, so a pending after-piece that errs still leaves the before-piece's run covered.
   - The forced-error row's window holds the root and starts before the knot.
3. **Held for soundness, falsified for the threshold (finding 1).**
   - Over 146 fixtures at ε 1e-9, 1e-12 and 1e-6, every band bracket holds the exact root. Every crossing past the box refuses at f64, Interval misses nowhere, and Dual64 equals f64 bit for bit.
   - My answer to the lane's question: the sum is not the honest stand-in. Read `L` per coordinate as `max(|Pᵢ|, |Oᵢ|, |Pᵢ − Oᵢ|)` off the cover box, together with the form's constants.
4. **Held.**
   - Mutants (geom-brep composite, store, end-rule, door, rows, piece and arc_held: 118 rows, base all green):
     - dropping `+|Oᵢ|`: red, `the_shallow_fixtures_hold_the_models_root`;
     - zero reach for `Closing::Band`: red, `a_crossings_bracket_encloses_the_models_root` and the six-fixture row;
     - the door proving band ends: green (finding 3).
   - `max(|P|, |O|)` alone reds the six-fixture row. The `max(|P|, |O|, |P − O|)` form does not.

## Style

Questions exercised: Q3, Q4, Q6.
- **Q3, sure.** `the_composites_remaining_refusals` and the forced-error row force the knot arm's error only through the past-box `Meter`. `closed`'s `Escalated` inside the knot arm is not forced by any row.
- **Q4, likely.** `walk_joined`'s "Pierce In where … the bracket's ends stand inside the span" is unreachable for the joined brackets it was written for (finding 2).

## Executed

- Build of 900679ed4.
- Probe of 146 fixtures × 3 ε × {f64, Interval, Dual64} against an exact Python-Fraction oracle.
- The same probe under the `max` L, at ε 1e-9 and 1e-12.
- The knot-drop scan.
- The door scan under the prove mutant.
- A topo scan of 96 joined-end readings.
- 4 geom-brep mutants plus `max` L over the rows.

Not executed: the tour and `[render]` read, the full fast set, the other review's 1000 km fixtures directly (only their row), Sym and Probe scalars.

## Deviations

None silent. The pass's "steep row oracle carries degree" and the gate fixes were outside these four rulings and were not re-read. No glimpse of the other label's branch, analysis, the orchestrator branch or later comments.
