## For Ev

**Decision (likely).** Ratify the two "Float rounding" sentences with no clause after "names the stop that ended it". Write the rule on the arm of a stopped loop's refusal once, in DESIGN `[tolerance.recourse]` (iv), where refusals' arms already have their one place, and word it to cover every approximation that stops short, not only stalls caused by float spacing.

**Text to ratify.**

1. `crates/geom-core/README.md`, "Float rounding":
 > "An iteration whose progress the spacing of floats ends stops on its own progress, read off its iterates; its refusal names the stop that ended it. The spacing of adjacent floats at a coordinate is a fact about representable numbers, which a site may hold and compare exactly; a count of spacings standing for a computation's error is an estimate, which no site holds."

2. `docs/DESIGN.md` `[tolerance.recourse]` (iv), after the sentence defining "definite":
 > "An approximation that stops short of its target (a settle, a fit, a projection, a refinement) is read by the value it stopped at: its refusal is definite only where that value certainly lies on the refused side, and otherwise ends as its undecided sibling does."

**Terms.**
- *Spacing*: the gap between adjacent floats at a coordinate, 1.1e-13 m between 512 m and 1024 m.
- *Band*: within ε is "the same point", past K·ε is "definitely apart", and between is undecided.
- *Arm*: which of those a refusal stands on. *Definite* (sign-certain) means certainly on the refused side.
- *March*: the untrusted `f64` tracer of an intersection curve.
- Newton *settles* each state onto both surfaces.
- The *residual* is how far off a state stays.
- *At rest*: a finished body being checked rather than built. There, a definite miss ends "kernel or file defect".

**Why there, and not in "Float rounding".**
- **The tree reads one event three ways today** (`crates/geom-brep/src/ssi.rs`, `SsiError::end`):
- Five endings stand definite with no value read: a step that will not settle (`StepRefinementFailed`), an end that will not settle (`EndNotOnLocus`), an unmatched crossing, a march short of its fit, and fits that fail on their own arithmetic.
- The foot's ending says the opposite in its comment: "limb 1 was never decided, so no door may read it as a definite miss".
- Refinement's stalled ending takes no arm and goes straight to the last resort.

Two descriptions of one event that disagree are a gap in the rule, not in each site.
- **(iv) does not close that gap.** It is headed "The rule binds a predicate's DEFINITE arms too" and defines "definite" for "the reading". It does not say what a stopped loop's reading is, and "a number decided it" lets an author count "missed its target" as definite.
- **One place.** DESIGN's table of canonical places gives a refusal's recourse to `[tolerance.recourse]`, and calls a second place a defect. A clause in "Float rounding" would be that second place.
- **Wider than float spacing.** Only two of the five endings are settles. A clause in "Float rounding" would fix those two and leave the fits and the crossing as they are.
- **What it changes.**
- At a build, these endings read the same words on every arm, so a build sees no change.
- At rest, a definite arm on a stall caused by rounding ends "kernel or file defect", which is false.
- The slab bisection reads every failed settle as "outside", the same mistake inside a build.
- Under the sentence, all of these read the value: undecided within K·ε, definite past it. K's headroom absorbs `f64` rounding (`[verdicts]`), so a stall caused by rounding never lands definite.

**Agreed by every report and unchanged.**
- Every loop stops on its own progress and holds no number that stands for rounding.
- The march keeps a state within ε.
- No cause clause.
- Scale is not asked of you.
- The march's stop lands with its door's re-posing (reading far pieces about a point of their own) as one unit, per your PR 8299 answer. The other loops land at once.

**One story to fix with this.** Refinement's stalled ending says "the refused residual stopped falling, so at this ε and scale it is the arithmetic's floor, not the geometry's size".
- Its cause is inferred from two rounds that did not fall, not shown.
- It should name the stall and the last resort and drop the inference, as limb 2's story now does.

**The line to rule on, where the reports still differ:**
> *Is the rule on a stopped loop's arm written in "Float rounding" (scoped to stalls caused by float spacing, as the clause ", on the arm the band gives what it stopped at"), or in `[tolerance.recourse]` (iv) (scoped to every approximation that stops short, as sentence 2 above), or not written because (iv) already says it?*
- I recommend (iv).
- The "Float rounding" sentences in item 1 are the same under the second and third answers, so they can be ratified without waiting.

**Confidence.**
- The facts of the tree: sure; checked on `origin/main`.
- That (iv) is the right home: likely.
- The wording of sentence 2: your call.

## For the orchestrator

**I am moved, from the arm clause in "Float rounding" to a sentence in (iv).**
- The report that read every march ending gave two facts I did not have:
- the five definite endings and the foot's contrary comment, which together make a gap in the rule rather than one site's bug;
- the one-place table, which my clause would have breached.
- **My round-8 argument is answered.** Its factual half stands: (iv)'s heading limits it to a predicate's arms. But it argued for the wrong home.
- **The difference from that report:** it leaves Ev a yes/no on whether (iv) already says this. I recommend writing the sentence, because the tree reads it three ways today, and that is evidence the text does not say it.

**Checked on `origin/main` this round:**
- `SsiError::end` in `crates/geom-brep/src/ssi.rs` (around lines 1580–1720):
- `StepRefinementFailed`, `EndNotOnLocus`, `CrossingUnmatched`, `MarchShortOfFit` and the `Fit(...)` arms end `End::Unsized(Unsized::Fit, RefusedArm::SignCertain(None))`;
- `FootPointInconclusive` ends `End::NotYet(..)`, under the comment "limb 1 was never decided, so no door may read it as a definite miss";
- `RefinementExhausted { Stalled }` ends `End::last_resort(STEP_BUDGET_FLOOR_RECOURSE)`, and that constant (`ssi.rs:2350`) carries the inferred-cause wording quoted above.
- `docs/DESIGN.md` `[tolerance.recourse]`, (iv)'s heading and definition, and the one-place table.

**Taken, not checked:**
- that `Unsized::Fit` aborts with the defect ending past a build;
- (iv)'s provenance: PR 5134, merged by `evgunter`;
- that no door past a build runs a march (that search was not exhaustive).

**Ran nothing.** No worktree; nothing running.
