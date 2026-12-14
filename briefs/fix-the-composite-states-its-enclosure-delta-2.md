# Fix list: PR 9147's second delta re-read (SCALAR, the ring composite states its enclosure)

Both re-reads of frozen head `900679ed4` are in, and both read **APPROVE-WITH-FIXES**: rulings 1, 2 and 5 hold, and ruling 3 holds for soundness. Their rows are on `scalar/review-composite-r1` @ `4ad67eee61` and `scalar/review-composite-r2` @ `40c075523c`; read them. Every item below is the orchestrator's ruling; the two reports follow verbatim.

Merge `origin/main` in first (merge, never rebase). `docs/prompts/implementer-discipline.md` binds, foreground rule included: never arm waiters or background chains for your own builds or tests, and launch anything that outlives a 600 s call `setsid`-detached, then poll it in the foreground.

## Rulings

1. **R1 E1 and R2 F1 (MINOR, demonstrated, both): `L`'s per-coordinate sum `|Pᵢ| + |Oᵢ|` overstates the numbers the chain rounds at, so parts inside the box refuse. TAKEN, in R2's form.**
   - `lever_length` reads, per coordinate, the largest magnitude the chain carries: `L_i = max(|lo_i|, |hi_i|, |O_i|, |lo_i − O_i|, |hi_i − O_i|)` off the part's cover box, joined with the form's constants as now.
   - R1's `max_i max(|Pᵢ|, |Oᵢ|)` is ARGUED DOWN as the threshold. The chain carries `Pᵢ − Oᵢ` and rounds every later product at that size. A bound that leaves that number out rests on a measurement, not on the check's bound (DL5.2). R1's own measurement fits under it anyway.
   - So the 1 km cylinders, whose `|P − O|` passes the box, still refuse, and `the_shallow_fixtures_hold_the_models_root` stands as it is.
   - **Rows:**
     - R2's `a_part_beside_its_chart_origin_inside_the_box_is_answered` goes green.
     - Port R1's tilted 1 km cylinder through a point beside the origin, and its 1 km sphere, as rows: each is admitted as a band bracket that holds the exact root.
   - **Docs:** `lever_length`'s doc says exactly what the code reads, and why `|P − O|` is in it.
   - **The PR body's "What moved"** names what flips: R2's 610 m parts are now answered; at (480, 360, 0) the sine-0.9 crossing reads steep, with an adjacent-float bracket.

2. **R1 E2 (MINOR, demonstrated: a zero reach on `joined` stays 515/515 green): a joined bracket's reach is unpinned. TAKEN.** Extend the from-below assertion, that the stated reach covers the bracket, to `Closing::Joined`. A joined bracket's reach forced to zero must red a row; name the row in the body.

3. **R2 F2 (MINOR), R1 E3 (NOTE) and R2 style Q4: a joined shallow bracket never reads `Inside`, so a crossing whose bracket lies wholly inside the face refuses. FILE; fix the sentence here.**
   - The two reports read ruling 1 differently. R2 expects `Pierce … In` where the whole bracket stands inside the face. R1 reads the refusal as right, since the bracket runs from the span end and never stands inside the span.
   - Both readings leave an open question: whether a crossing within reach of an end vertex that lies on the face is that vertex's meeting (the steep `y = 0` answer, `NoInterior`) or a pierce of the face's interior. That is a design question, and not for this pass.
   - **File** `a-joined-shallow-bracket-wholly-inside-the-face-refuses` on SCALAR's slate:
     - P2, cost M, `design: true`;
     - cite R2's probe (start 30Kε and root 50Kε inside the face; `y = 1, 3, 100, 450`; and the ×30 slope at every `y`) and R1's scan (25 place and 335 refuse at 1e-9; 29 and 91 with the start 50 escalations inside);
     - state the question above.
   - **Fix here:** `walk_joined`'s doc ("Pierce In where … the bracket's ends stand inside the span") is unreachable for the joined brackets it was written for. Say what it reads.
   - **The `InvalidInput { operand: B }` mapping** lays the kernel's own limit on the operand. Grep the tracker for a row on how the composite's refusals map into `BooleanError` (`work/cleavetail/boolean-refusal-operand-field-means-two-things.md` is related, not the same). Add your evidence to a row that covers it, or file one at P3.

4. **R1 E4 (NOTE) and R2 F3 (NOTE): the equivalent-mutant argument is right, and one sentence of it is false. TAKEN.**
   - "Decided past the band … is the exact sign" is not true; ruling 3 exists because it is not.
   - Rewrite the sentence. A sign `decide` reads past the band is the f64 value's sign, which `prove` reads the same. The mutant differs only at an end within the band, which a walk-minted `Band` bracket never has. No scalar mints one otherwise: `Interval` mints no `Band`, and a dual reads the value channel.
   - No row is owed: there is no test constructor for a stated `Band` bracket.

5. **R1 E5 (NOTE, demonstrated, on main): three ulp-start torus fixtures at ε 2e-13 refuse with a point window `(end, end)` (`spline_composite_end_stretch`, `past_the_end`), though the exact root stands 2.4 bands inside the span. FILE.**
   - Find whether anything re-reads a refusal's window: an escalation, or a caller narrowing on it.
     - If something does, the window can hide the root from that re-read. File at P1 and say who reads it.
     - Otherwise it is a mislabelled diagnostic. File at P3.
   - Cite R1's fixtures, and that `past_the_end` is on main.

6. **Style. TAKEN.**
   - **R2 Q3:** no row forces `closed`'s `Escalated` inside the knot arm. Add one that does, and assert that the window holds both pieces. If it cannot be forced, say why in the body.
   - **R1 Q1:** the door keeps a private `Read` enum (`certify.rs`, by `Read`) with the same three cases as `Closing`: two spellings of one thing. Make the door read `Closing`, unless a crate boundary or a real difference in meaning forbids it; say which.

**After this pass:**
- No re-review: every item is MINOR or below, and I read the delta myself.
- Push, update the PR body (the report comment too, if it carries the moved text), and tell me by `send_message` with the head and the filed row ids.
- Tell me also what changed in the body's "What a composite crossing hands its readers now". PRs 9176 and 9200 stack on it.
- Do not touch the P3 wording row the PR filed.

## R1's second re-read, verbatim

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

## R2's second re-read, verbatim

r2, second delta read of PR 9147 at 900679ed4 (rulings 1, 2, 3, 5). Rows: scalar/review-composite-r2 @ 40c075523c.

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
   - Probe: R1's cubic and brick, start 30Kε inside the face and the root 50Kε inside. At y = 0 (steep) it reads `NoInterior`, the end vertex's, as SPLICE's "started inside the face" convention says. At y = 1, 3, 100 and 450 it refuses `RUN_ACROSS_THE_TRIM`, although every candidate lies inside the face.
   - With a slope ×30: start 1.33Kε inside, root 2Kε inside, the same refusal at every y including 0.
   - This is honest but over-refusing. The ruling's "Pierce … In where the whole bracket decides" is never reached for a joined bracket, only for Interval's proved ones.
   - The refusal surfaces as `BooleanError::InvalidInput { operand: B }`, which blames the input. That mapping predates this pass.
3. **NOTE, DEMONSTRATED. The door proving instead of deciding a band bracket's ends is equivalent in practice.** A 1203-fixture scan of span starts within ±2·10⁻¹³·L of the plane (sines 1e-2 and 1e-4, at 0.5 m and 300 m) gives identical door outcomes under the mutant: 600 joined, 136 end, all Ok. The body's argument is right at f64. The one case a row could tell apart, form and residual parting in sign at the end, did not occur. Interval never mints `Band` or `Joined`.

## Rulings

1. **Held.**
   - Scan of R1's fixture: offsets y ∈ {0, 0.3, 1, 3, 100, 450}, roots from 50Kε outside the edge to 2000Kε inside, two slopes, ε 1e-9.
   - No silent loss. Every `NoInterior` is either a root off the face with the start off it, or a start inside the face (the vertex's meeting).
   - No pierce on an undecided side: every `Pierce` is steep, at y ≤ 0.3, with the root within [−0.5ε, 2Kε].
   - Everything else refuses typed: `RUN_ACROSS_THE_TRIM`, or `Escalated(OnEdge)` with margin 1.25e-9.
   - R1's y ≥ 1 refusal is right, since the joined bracket runs from the start (18Kε outside) across the edge. Finding 2 is the over-refusal beside it.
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

Not executed: the tour and `[render]` read, the full fast set, R1's 1000 km fixtures directly (only their row), Sym and Probe scalars.

## Deviations

None silent. The pass's "steep row oracle carries degree" and the gate fixes were outside these four rulings and were not re-read. No glimpse of the other label's branch, analysis, the orchestrator branch or later comments.
