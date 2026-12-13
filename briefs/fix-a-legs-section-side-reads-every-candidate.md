# Fix pass: PR 9176, a leg's section side reads every candidate

The review came back APPROVE-WITH-FIXES with no MAJOR. Its rows are on `scalar/review-legs-section` @ `356873a92`, two commits on your frozen head `c6a70a1925`. Merge that branch in to take them; it leaves `on_surface.rs` and `region.rs` byte-identical. The report is reproduced at the end of this brief.

`docs/prompts/implementer-discipline.md` binds, foreground rule included: never arm waiters or background chains for your own builds or tests, and launch anything that outlives a 600 s call `setsid`-detached, then poll it in the foreground. Merge, never rebase.

## Two halves

**Now, on your current base.** Items 1–9 do not depend on 9147's fix pass. Do them first and push.

**After 9147's F1 build lands on its branch.** I will forward its head. Merge it in, then do items 10–12. That build changes how an `f64` crossing states a shallow root: it is held in a wider bracket, decided at the band, about `2Kε ÷ sine` long. Your rows sit at sine `1e-3`, exactly that regime.

## Items

1. **Port the review's four rows:**
   - `a_far_curved_edges_reading_is_both_scalars` (pins "a refusal at any scalar is that refusal" and reds M6);
   - the two other oracle rows in `section_side_oracle_rows.rs`;
   - `ruled_region_rows::a_spline_crossing_on_two_halves_of_a_rulings_plane_blocks_the_path` (reaches `region.rs`'s arm by two definite sides, and reds M7 and M8).
   Keep the dual-with-tangents lanes they add (style Q3).
2. **Finding 4: `Blocked` is the wrong class for a `Reach` that includes a `Zero` side.**
   - `ray_walk.rs:89-94` says a reading a tighter ε could decide is never `Blocked`. `[Zero, Positive]` is such a reading; two definite opposite sides, or an `f64` stretch, are not.
   - Split the arm by what the reading is, using the classes `ray_walk.rs`'s taxonomy already has, and pin each with a row.
   - Fix the surface error too. Today the user is told `PointInSolidError::EdgeCarrierUnsupported` (`region.rs:104`) when the cause is a crossing beside a leg's bound. Name the cause.
   - If the taxonomy has no class for it, stop and tell me.
3. **One spelling of a reach refusal (style Q1/Q2, the deviation).** The brief asked for `Unsettled::Reach` threaded through. Fold `MeetRefusal::Reach { door }` into it, so `region.rs` handles one arm, not two held together by a comment. That also removes the `door` field's two `unreachable!`s (style Q7).
4. **One home for "decide for every candidate" (style Q1).** `on_surface.rs`'s `every_candidates_side` is `face_reading.rs`'s `every_candidates_walk` with another payload, including its order rule. Give the shape one home, generic over the payload; the reviewer points at `Each` in `cross.rs`. If folding it reaches outside this unit's files in a way you judge too wide, file it as P2 instead and say why.
5. **Findings 7 and 8, and style Q5: the docs and the body say what the fold does.**
   - With three or more scalars, two differing definite sides before a refusal answer `Reach` (`on_surface.rs:1229` returns first). Fix `every_candidates_side`'s doc and the body's "whichever comes first".
   - The refused brackets run from `8.8e-11` to `5.7e-5`.
6. **Finding 1: the body's "Not done".**
   - The gate's one red is main's `offer_rows::every_withdrawn_tolerance_stays_withdrawn`, open row `work/green/main-red-a-withdrawn-offer-meets-a-march-refusal-at-the-transverse-frames-reach-past-tangency.md`. Say so.
   - The change filter skipped the python suite. The reviewer ran it with a probe (1,079 OK, finding-free); cite that instead of "the gate has it".
7. **Comments (style Q2/Q5, Q3):**
   - `region.rs:447-449` describes "candidates on different sides" and calls two definite sides "the ring composite's limit". Every measured refusal is a stretch, and two sides are not the composite's limit. Make it say what the arm meets.
   - Rename or split `candidates_on_two_sides_of_the_generators_bound_refuse`, which passes at `Interval` for a reason other than its name.
8. **Style Q5:** the fixture edge is off the cylinder, against `OnSurface::edge`'s premise. Add one fixture where the subject is reachable on-surface (a sphere's pole, a cone's apex or a torus), or state in the row's doc why the off-surface edge pins the reader. Prefer the fixture if it is cheap.
9. **Small:**
   - `work/scalar/the-crossing-reach-left-second-homes.md`: refresh its stale line citations (`cross.rs:691`, `:603`, `on_surface.rs:1430`).
   - `read_carrier`'s `Cow` builds the leg's carrier twice: take it if it is a few lines; otherwise leave it.
10. **(After the base) Finding 6 and finding 3's f64 half.**
    - Re-run your rows against 9147's F1 head.
    - Where an assertion leaned on the old adjacent `f64` bracket at sine `1e-3`, move the fixture steeper so the reader's row does not ride the shallow regime.
    - Add one row that builds an **`f64` stretch** on purpose under the band bracket and pins that it refuses (M5).
    - Report every assertion that changed.
11. **(After the base) The filed rows:**
    - Close the P1 near-zero row if the 209 refusals are gone at the new base, as the reviewer measured they would be.
    - Re-assess the P3 `departure` row against F1's band bracket. The reviewer argued it cannot bite on an adjacent `f64` bracket but could on a wide bracket at a far parameter, and F1 makes wide `f64` brackets. Re-prioritise it with a dated section saying what you measured.
12. **(After the base) Finding 5, the sweep miss: file a P2 row.**
    - `region.rs:1176-1178` (`offer`) places each landing by `values.place(y, D::AT, band)`. `Leg::short_of_end` (`region.rs:907-917`) and `off_leg` (`region.rs:471`) read the candidate's point alone, and crossings are ordered by that place.
    - On a cylinder face, a shallow crossing's reach lies along the ruling, so the bound a candidate can straddle is the leg's start, its end or another crossing.
    - The start looks protected by the boundary pre-pass. A closed `End` and the order of two crossings have no such argument.
    - Measure first whether F1's wider band bracket makes it reachable on a fixture. If it does, it is this unit's and goes in as a fix with a row.

Report the new head, every assertion that moved, and every deviation with its reason. Update the PR body so it describes the unit as it then stands.

---

## The review, as delivered

# Review: PR 9176 at c6a70a1925 (diff 4c9c76dfd...c6a70a192)

**Verdict: APPROVE-WITH-FIXES.** The reader is right: against an independent oracle it decides for every candidate on a curved edge, at a knot and beside both ends. No finding is MAJOR. The fixes are rows (two guarantees are unpinned or pinned only through behaviour the base is about to change), one refusal class in `region.rs`, and a sweep miss that owes a filed row. The gate is red on this head for a row that is also red on the base.

Rows: `scalar/review-legs-section` @ `356873a92` (two commits on the frozen head, no trailers). `on_surface.rs` and `region.rs` are byte-identical to the frozen head there.

## Findings

1. **MINOR, DEMONSTRATED. The gate is red on the frozen head, and the body's "the gate and the nightly have them" does not hold for the python suite.**
   - `gate ok` and `slow set` concluded `failure`: `topo boolean::refusal_routes::offer_rows::every_withdrawn_tolerance_stays_withdrawn` panics at `offer_rows.rs:2019` (`transverse_frame_reach_past_tangency ... MarchRefuses("limb 3 ...")`: Pass).
   - It reproduces locally at the head and at the base `4c9c76dfd`, so it is not this PR's. I did not check main.
   - The `python suite` and `interval` jobs were **skipped** by the change filter on this head. I ran the python suite myself (finding-free, see Claim 4).
2. **MINOR, DEMONSTRATED (mutant green). "A refusal at any scalar is that refusal" is unpinned by the PR's rows.** Mutant M6 (a later scalar's `Err` ignored once a definite side is held) leaves both PR rows green. My row `a_far_curved_edges_reading_is_both_scalars` reds it.
3. **MINOR, DEMONSTRATED (mutant). "A stretch refuses" is pinned only through today's `Interval` `Stretch`.** Mutant M5 (`Each::Stretch` falls back to the candidate) reds the PR rows only on their `Interval` assertions. No row builds an f64 stretch. In `topo`, the only rows that reach the new `region.rs` arm are the four near-zero rows (209 readings), which 9147's adjacency fix removes.
   - Mutant M8 (`Reach` → `Ok(vec![])`, a silently lost crossing) is red today only in three of those four rows. After the base's fix, nothing in `topo` would reach the arm.
   - Mutant M7 (`Blocked` → `Graze`) is green across all 240 `topo` region rows: the choice of `Blocked` is unpinned.
   - My row `ruled_region_rows::a_spline_crossing_on_two_halves_of_a_rulings_plane_blocks_the_path` reaches the arm by two definite sides, with no wide bracket, and reds M7 and M8.
4. **MINOR, BY-INSPECTION (partly exercised). `Blocked` is the wrong class for one population of `Reach`.** `ray_walk.rs:89-94` says a reading a tighter ε could decide is never `Blocked`.
   - `[Zero, Positive]` differs and refuses `Reach` (`on_surface.rs:1228-1229`), so `region.rs:450-452` blocks it. A tighter ε makes the `Zero` a `Positive` and the reading is kept. A lone `Zero` grazes (`region.rs:470-475`). My far-edge oracle row draws such pairs and they answer `Reach`.
   - Two definite opposite sides and an f64 stretch are tolerance-independent, so `Blocked` fits those.
   - The refusal surfaces as `PointInSolidError::EdgeCarrierUnsupported` (`region.rs:104`): the user is told the spline carrier is unsupported when the cause is a crossing beside a leg's bound.
5. **MINOR, BY-INSPECTION. The sweep missed the next reader of the hand-on.** `region.rs:1176-1178` (`offer`) places each landing along the leg by `values.place(y, D::AT, band)`, and `Leg::short_of_end` (`region.rs:907-917`) reads it against the leg's end; `region.rs:471` reads `off_leg(m.point)`. All take the candidate's point alone. Crossings are then ordered by that place.
   - On a real cylinder face an edge crossing a ruling's plane shallowly runs along the ruling, so its reach lies along the leg, not toward the axis. The bound a candidate can straddle there is the leg's start, end or another crossing, not the section's.
   - The leg's start looks protected: a start between two candidates is within `step × sine` (under the zero band) of the edge, so the boundary pre-pass reads it ON. I found no such argument for a corner (`End`, closed) or for the order of two crossings. Not demonstrated. Owes a filed row.
6. **NOTE, DEMONSTRATED. The PR's rows sit on the held-out design question.** Both use a sine of exactly `1e-3`, the regime 9147's fix brief holds out ("sines below 1e-3 at the default ε"). If an f64 crossing comes to state a wider bracket for a shallow root, the `[0, 1]` row's f64 answers become `Stretch` and the two-sides row's `Each::Every([Negative, Positive])` assertion fails. The reader's code does not depend on it.
7. **NOTE. Brief correction, claim 1.** With three or more scalars, two differing definite sides before a refusal answer `Reach`, not that refusal (`on_surface.rs:1229` returns first). The body says "whichever comes first"; the brief says "any". Composite brackets at f64 are two scalars, so this needs an `Interval` or `Advance` bracket of three or four.
8. **NOTE. Body correction.** The refused brackets run from `8.8e-11` to `5.7e-5`, not from `5.7e-10`.

## Claims

1. **`keep` decides for every candidate: HELD at f64 and Dual64; at Interval never contradicted.** A cubic spline edge with a simple interior knot, bowed ±0.3 m, crossing at `0.0137`, `0.9871` and within one scalar either side of the knot, over `[10⁹, 10⁹+1]` and `[0, 1]`, 32 offsets across both halves and the band. A de Boor oracle on the unit domain shares no kernel code.
   - Every f64 answer matched (kept sided, kept unsided, dropped, `Reach`, `Section`), and a dual with nonzero tangents answered as its base. Kept sided implied the true crossing on the generator's half; dropped implied the mirror half.
   - Interval refused or agreed with the oracle; it never answered against it.
   - A crossing in band of an end reads at the end, or at `10⁹` is left in the composite's own `Reach` window.
   - A knot of full multiplicity (a crease) is windowed by the door before this reader (`walk.rs:1211-1224`); I did not build one.
2. **`landings` arms.** `Blocked`: consistent with the composite's `Unsettled::Reach` window in the same function (`region.rs:426-438`), wrong for the `Zero` population (finding 4). `unreachable!`: **HELD** by inspection. Both `across` and `under` cross a `Surface::Plane`; the plane column of `route` is `PlaneCrossing` (`Walked::found`), `SpiricPlane` (`Walked::found`, `spiric_plane.rs:106`) and `SplineComposite`. `Held::Bisected` comes only from the conic quadric and torus doors, `Held::Advance` only from the spline-face door.
3. **Hand-ons: HELD at f64 and a dual.** The candidate is one of the bracket's two scalars and `m.place.point()` is the edge's point there (oracle row, to `1e-14`). At Interval it is **moot today**: every composite crossing refuses, so none is handed on. The storing door admits anywhere in the hull `(lo.lo, hi.hi)` (`certify.rs:3023-3026`), which `decide_each` covers only by refusing.
4. **What moved: HELD, with finding 1.** A differential probe (old candidate-alone read beside the new one) over the `ci` profile of `geom-brep`, `topo`, `sweep` (10 988 passed):
   - exactly **209 moved readings, in exactly the four rows the body names (110 / 42 / 41 / 16)**, all f64, all `Stretch`, all previously `Positive`;
   - 1 178 other proposed readings unchanged (1 096 f64, 82 dual); no Interval proposal reaches the reader outside the unit's rows; no reading moved to or from `Section`.
   - Python suite on a wheel carrying the probe: 1 079 OK, zero probe lines, so it never reaches a proposed place here. No base build was needed.
   - The base's adjacency fix undoes all 209 (every bracket is near parameter 0). It does not undo the Interval refusals: 9147's fix 4 is text only.
5. **Rows can go red: HELD for the three mutants** (lower end, upper end, candidate alone all red; the third reds both rows). See findings 2 and 3 for what stays green.
   - The `[10⁹, 10⁹+1]` knot vector is admitted (`KnotVector::clamped` bounds only `KNOT_MAGNITUDE_MAX = f64::MAX/2`), so an imported NURBS reaches it. Two differing sides need `|t|/width` above about `4.5e7 / length(m)`: admissible, unusual.
   - Assertions that hold only through today's Interval `Stretch`: all three in the one-side row (cited to the filed row), and the Interval one in the two-sides row, which would likely become `Section` under a one-enclosure read. None leans on the 64-halving backstop.
6. **`LegOverEdge`: HELD.** `SurfaceCurve::carrier` is a circle or a line (`on_surface.rs:959-964`) and `under` crosses a plane.
7. **Filed rows.**
   - P1 (near-zero brackets): correct, and it **duplicates 9147's fix 2**, which closes it.
   - P2 (Interval `Stretch`): correct and not closed; fix 4 only corrects text.
   - P3 (`departure`): **not a defect on adjacent f64 brackets**, by argument, not demonstration. A sample past the true root must be a scalar inside the bracket, which is only the candidate, and the candidate is decided `Zero` on the surface by `ROOT_ON` (`walk.rs:1232`), so it reads in band and not a side. It could bite only on a wide bracket at a far parameter.
8. **The sweep: FALSIFIED in part.** Finding 5 is a reader neither pass found.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 only on `section_side_rows.rs` (whole); `on_surface.rs` read at 950-1610, not end to end.

- **Q1, sure.** `on_surface.rs:1217` `every_candidates_side` is `face_reading.rs:788` `every_candidates_walk` with another payload, including its order rule. The fix mints the second copy of the shape it borrows; `Each` in `cross.rs` is the home neither consumer hosts. A third reader will copy it again.
- **Q1/Q2, sure.** A reach refusal now leaves `meet` in two spellings: a window `CrossWhy::Method { fault: Unsettled(Reach) }` inside `MeetRefusal::Windows`, and `MeetRefusal::Reach { door }`. `region.rs:447-452` handles them in two arms held together by a comment ("as its windows' are"). The brief asked for `Unsettled::Reach` threaded through.
- **Q7, likely.** `door` on `MeetRefusal::Reach` takes one value in practice. It costs two new `unreachable!`s for states the types allow (`on_surface.rs:1482`, `region.rs:453`).
- **Q2/Q5, likely.** `region.rs:447-449` describes "candidates on different sides", but every measured refusal (209 of 209, and all at Interval) is a stretch. It also calls two definite sides "the ring composite's limit", which it is not.
- **Q3, sure.** The Dual64 lanes lift with a zero tangent (`section_side_rows.rs:80`): a tangent leaking into a decision would not show. My rows add a dual with tangents.
- **Q3, likely.** `candidates_on_two_sides_of_the_generators_bound_refuse` passes at Interval for a reason other than its name (a stretch).
- **Q5, likely.** The fixture edge is off the cylinder (`section_side_rows.rs:1-6` says so), against `OnSurface::edge`'s stated premise. On a cylinder the axis is never near an on-surface edge; the subject is reachable at a sphere's pole, a cone's apex or a torus.
- **Q5, sure.** `every_candidates_side`'s doc ("a refusal at any is the reading's own") promises more than the fold does (finding 7).
- **Q4, unsure.** `work/scalar/the-crossing-reach-left-second-homes.md` gained a dated note while its line citations (`cross.rs:691`, `:603`, `on_surface.rs:1430`) went stale.
- **Q7, unsure.** `Cow` for `read_carrier` exists to unify a borrow with a value `under` already rebuilds; the leg's carrier is built twice.
- **Q6, sure.** The body's "Not done" leans on the gate for the python suite, which the gate skipped.

## Executed

- Built the head; ran the PR's two rows (pass).
- Wrote and ran four rows (three in `geom-brep/src/curve_pair/section_side_oracle_rows.rs`, one in `topo/src/ruled_region_rows.rs`); all pass at the head, fmt and clippy clean. The two sweeps take 0.7 s and 0.8 s unoptimized here; I did not time them at CI's opt level.
- Eight mutants: M1-M3 (the PR's), M4 differing sides keep the first, M5, M6, M7, M8.
- The differential probe over three crates' `ci` profile and the python suite (probe confirmed in the wheel).
- The red slow-set row at head and base.
- `work.py lint`: ok.

Not executed: the slow set beyond that row, the `interval` job, a base wheel, a region-level verdict (`read_path`) on the far fixture, a demonstration of finding 5 or of P3, main for the red row.

## Deviations

- **A new `MeetRefusal::Reach { door }` instead of threading `Unsettled::Reach`** (disclosed in passing). Not better than the brief: it is the second spelling above. Owes a follow-up or a fold.
- **Interval refuses every composite crossing** (disclosed, filed P2). Acceptable as filed.
- **Python suite and slow set not run** (disclosed as the gate's). The gate skipped one and is red on the other: finding 1.

## What the interruption cost

Nothing material. The worktree, the unpushed rows, the scratch logs and the build directory all survived; no detached job was running when the turn died. The final mutant rerun on the trimmed rows had already printed (same reds as above). I re-verified the rows, lint and reader files before pushing.
