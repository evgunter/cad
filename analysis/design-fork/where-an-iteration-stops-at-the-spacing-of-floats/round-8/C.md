## For Ev

**Decision (likely).** Ratify the two sentences for "Float rounding" (`crates/geom-core/README.md`) with no clause after "names the stop that ended it". I held the arm clause last round and have moved.

> "An iteration whose progress the spacing of floats ends stops on its own progress, read off its iterates; its refusal names the stop that ended it. The spacing of adjacent floats at a coordinate is a fact about representable numbers, which a site may hold and compare exactly; a count of spacings standing for a computation's error is an estimate, which no site holds."

All three reports agree on what the code does: a loop that stops short of its target refuses undecided when the value it stopped at is inside K·ε, and sign-certain past it. The only difference left is whether "Float rounding" says so. I recommend it does not: a refusal's arm has its one place in DESIGN `[tolerance.recourse]`, and nothing a user sees today turns on it.

**Terms.**
- *Spacing*: the distance between adjacent floats at a coordinate, 1.1e-13 m between 512 m and 1024 m.
- *Band*: within ε is "the same point", past K·ε is "definitely apart", between is undecided.
- *Arm*: which of those a refusal's value fell in. *Sign-certain* (or *definite*) means certainly on the refused side.
- *March*: the untrusted `f64` tracer of an intersection curve. Newton *settles* each state onto both surfaces; the *residual* is how far off it stays.
- *Build*: an operation making a body. *At rest*: a finished body being checked. Read at rest, a definite miss is a stored contradiction and ends "kernel or file defect".

**Unchanged and agreed by all reports.**
- The loops' state: each stops on its own progress and holds no number standing for rounding.
- No cause clause in the sentence.
- Scale is not asked of you.
- The order: the march's stop lands with its door's re-posing as one unit, per your PR 8299 answer. The other loops land at once.

**The fact in question: does ratified text already bind the arm of a stopped loop's refusal?** Not clearly (likely).
- `[verdicts]` ("K's headroom absorbs f64 rounding by the run's admission rule", from your PR 6329) sits in the bullet on `f64` predicates. It gives the reason a rounding stall is not "definitely apart". Its subject is a named predicate's margin.
- `[tolerance.recourse]` (iv), which you merged in PR 5134, is headed "The rule binds a predicate's DEFINITE arms too". It says "'Definite' means the reading certainly lies on a refused side, whether the band, a number or a proof decided it".
- Neither says what the *reading* of a loop that stopped short is. It could be the value it stopped at, read by the band. It could be the plain fact that it missed its own target, which "a number decided".
- Main's tree shows authors taking it three ways for the same kind of event (`crates/geom-brep/src/ssi.rs`, lines 1586 to 1716):
- Five endings stand sign-certain with no margin: a step that will not settle (`StepRefinementFailed`), an end root that will not settle (`EndNotOnLocus`), a lost branch, a march short of its fit, and a fit that failed on its own arithmetic.
- The foot's ending says the opposite in its comment: "limb 1 was never decided, so no door may read it as a definite miss (a defect at rest, a damaged file at import)".
- Refinement's stalled ending takes no arm at all and goes straight to the last resort.

**Why no clause in this sentence all the same.**
1. **One place.** DESIGN's one-place table gives "a refusal's recourse" to `[tolerance.recourse]`, and (iv) is where "definite" is defined. A clause about arms in "Float rounding" would be a second place.
2. **The event is wider than float spacing.** Only two of the five endings are settles. A clause here would cover those two and leave the other three as they are.
3. **Nothing visible turns on it today.** At a build this kind of ending reads the same words and standing on every arm. The difference appears only past a build, and I found no door past a build that runs a march. That search was not exhaustive.
4. **The code change is in the agreed state either way.**

**The one line to rule on, if you want it settled now.**
*Under `[tolerance.recourse]` (iv), is a loop that stopped short of its target a definite miss only when the value it stopped at is past K·ε?*
- **"Yes, it already says that."** Nothing is written. The five endings are filed as defects against (iv) and fixed with the march's change.
- **"It does not say that."** One sentence is added to (iv), covering every approximation's miss; its wording is your call.
- Either answer leaves the "Float rounding" sentence above unchanged, so it can be ratified without waiting.
- If you would rather have the rule in "Float rounding" after all, the clause two reports carried is ", on the arm the band gives what it stopped at".

**A correction to my last report, on causes.** I said no refusal on main is forbidden by a cause clause yet allowed by ratified text. One is arguable.
- Refinement's stalled ending says "the refused residual stopped falling, so at this ε and scale it is the arithmetic's floor, not the geometry's size" (`ssi.rs:2350`).
- It holds no rounding figure, so `[simple.conditioned]` does not plainly forbid it. The cause is argued from two rounds that did not fall, not shown.
- I still recommend no cause clause in the sentence, for the same one-place reason. I would have that story name the stall and drop the inference, as limb 2's does (unsure). No measurement shows it false.

**Confidence.**
- The sentence without a clause: likely.
- That ratified text does not clearly bind the arm: likely; it is a reading of (iv)'s words and of the tree.
- That nothing visible turns on it today: likely; one search, not exhaustive.
- The wording is your call.

## For the orchestrator

**I am moved: from the arm clause to no clause.** What moved me was my own reading of main this round, not the "already bound" argument.
- Reading every `SsiError` ending showed the sign-certain label on a failed approximation at five endings, and the opposite reasoning at `FootPointInconclusive`.
- DESIGN's one-place table (`docs/DESIGN.md:316–324`) names `[tolerance.recourse]` as the one place for a refusal's recourse.

**Is my round-7 argument answered?** In part.
- Its factual half stands: `[verdicts]` binds predicates, and the tree is the witness.
- Its conclusion ("so the clause goes in Float rounding") does not survive two things I had not weighed: the one-place table, and that the clause would cover two of five endings.
- My round-7 fallback (no clause if (iv) is read broadly) is now my recommendation, on different grounds.

**Where I still differ, and what each difference rests on.**
- **From the report holding "no clause, already bound".** Same sentence, different reason. It rests on whether (iv)'s "the reading certainly lies on a refused side" fixes what a stopped loop's reading is. I say it does not: "a number decided it" lets an author call "missed its target" definite, as five endings do. The line for Ev above settles it, and the sentence is the same either way.
- **From the report holding the arm clause.** We agree on the fact; we differ on where the words go. It rests on one reading: whether a rule about a refusal's arm may sit in "Float rounding" when DESIGN's table gives refusals one place.

**Checked on `origin/main` (`11fcb8a706`), read-only.**
- `[verdicts]` line 530 was written in `31576a6c6e` (PR 6329, merged by `evgunter`).
- (iv)'s "a number or a proof" wording was written in `da123ab97b`, PR 5134, `merged_by: evgunter`, 2026-10-19. Ev's comments there are about stored contradictions being kernel bugs, which is the ending a wrong sign-certain arm reaches at rest.
- `Unsized::Fit` (`crates/geom-brep/src/recourse.rs`, `standing` and `recourse`): at a build, `Refusal::Unsettled` and the last resort on every arm. Past a build, `Err(Aborts)` and the defect ending on a sign-certain arm.
- `SsiError::end` in `crates/geom-brep/src/ssi.rs`: `StepRefinementFailed` (1684), `EndNotOnLocus`, `CrossingUnmatched`, `MarchShortOfFit` and five `Fit(...)` errors end `End::Unsized(Unsized::Fit, RefusedArm::SignCertain(None))`. `FootPointInconclusive` ends `End::NotYet(..)` with the comment quoted above. `RefinementExhausted { Stalled }` ends `End::last_resort(STEP_BUDGET_FLOOR_RECOURSE)`.
- `ResidualTrend::Stalled` is decided by `stopped_falling` (`ssi/refine.rs`): two rounds both in band, or both definite with the later no smaller. No fitted factor.
- The other report's point that limb 2's story is chosen partly by `64·extent·2⁻⁵²` (an estimate, not an enclosure) is right. Its other comparison is against 16 times an enclosure width. Moot, since no report keeps the cause clause.

**Not checked.**
- Whether any door past a build runs a march. `pcurve_cache.rs` says of its own door "this door ran no march"; I did not trace `topo`'s at-rest gate further.
- Whether the stalled-refinement story is ever false.

**To file** (I am read-only):
- the five sign-certain endings against the foot's opposite comment;
- `STEP_BUDGET_FLOOR_RECOURSE`'s argued cause.

**Ran nothing this round.** Reads were `git show`, `git grep`, `git log -S` and `gh api` on PR 5134. No worktree exists and nothing is running.
