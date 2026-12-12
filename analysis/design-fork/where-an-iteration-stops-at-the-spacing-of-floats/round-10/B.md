## For Ev

**Decision (likely; all three reports recommend this final state).** Ratify two pieces of text.

1. **"Float rounding"** (`crates/geom-core/README.md`), two sentences added:
 > "An iteration whose progress the spacing of floats ends stops on its own progress, read off its iterates; its refusal names the stop that ended it. The spacing of adjacent floats at a coordinate is a fact about representable numbers, which a site may hold and compare exactly; a count of spacings standing for a computation's error is an estimate, which no site holds."

2. **DESIGN `[tolerance.recourse]` (iv)**, one sentence added after "…so a proved zero tells the story of its exact and in-band siblings.":
 > "The same holds of a refusal no predicate decided: an approximation that stops short of its target is read at the value it stopped at, so its miss is definite only where that value certainly lies on the refused side."

If you hold that (iv) already says this, drop sentence 2. The code is the same either way.

**Terms.**
- *Spacing*: the gap between adjacent floats at a coordinate, 1.1e-13 m between 512 m and 1024 m.
- *Band*: within ε is "the same point", past K·ε is "definitely apart", and between is undecided.
- *Arm*: which of those a refusal stands on. *Definite* means certainly on the refused side.
- *Approximation that stops short*: a loop that ends before reaching its target, such as a root that will not settle onto a surface, or a fit that ends short of its bound.
- *At rest*: a finished or imported body being checked. There, a definite miss ends "kernel or file defect".

**Why sentence 1.** Today several loops stop on numbers that stand for float rounding:
- the intersection march predicts its rounding as 2 or 8 spacings, and refuses before trying any point;
- limb 2 of the edge certificate stops at 16 times a "rounding" width, and picks its story with factors of 16 and 64;
- the foot projector accepts only within an absolute 1e-13 m, which is less than one spacing past 512 m.

Your principle (PR 6329, kept on PR 8299) forbids holding such figures. Sentence 1 says what a loop stops on instead. It also lets the one exact scale check that is right by construction stand: a cell finer than the floats can cut is refused.

**Why sentence 2.**
- (iv) defines "definite" for a predicate's reading, under the heading "The rule binds a predicate's DEFINITE arms too". It does not say what the reading of a loop that stopped short is.
- **The tree takes this case two opposite ways** (`crates/geom-brep/src/ssi.rs`, `SsiError::end`):
- five endings label such a stop definite with no value read: a step that will not settle, an end that will not settle, an unmatched crossing, a march short of its fit, and fits that fail;
- the foot's ending says the opposite: "limb 1 was never decided, so no door may read it as a definite miss".
- **Past a build, a definite label on a stall caused by rounding ends "kernel or file defect", which is false.** K's headroom absorbs `f64` rounding (`[verdicts]`), so such a stall read at its value lands undecided.
- **The home is (iv), not "Float rounding".**
- The case is wider than float spacing: three of the five endings are not settles.
- DESIGN's table of canonical places gives a refusal's recourse to `[tolerance.recourse]` alone.

**Told, not asked.** This goes in with the code:
- **March.**
- Newton keeps its best state and stops at 1% of ε, after two corrections that do not improve it, or at its cap. A state is kept when its residual is within ε.
- A state not kept refuses with its residual, on its band arm.
- The slab bisection reads only a definite miss as "outside".
- Deleted: the predicted rounding counts, `SSI_SETTLE_MAX`, the refusal before marching and its endings.
- **Limb 2** stops on its existing stall and work stops and says which fired.
- Its 16× floor and its 16× and 64× story factors go.
- "Split the edge into shorter edges" goes. It is measured false: the far half of an edge keeps the whole edge's bound.
- **The foot and curve projectors, the certificate's refinement loop and its tube ladder** stop on their own progress. Today the refinement loop and the ladder run to their caps, 8–10 s, while reporting "Stalled".
- **Order.**
- The march's change lands together with the re-posing of its door (reading a far-placed piece about a point of its own), per your PR 8299 answer that a charge goes with its site's re-posing. So no in-box body trades today's instant refusal for a slow undecided one.
- Everything else lands at once; none of it refuses a body that certifies today.
- **Not asked:** whether placement in the box may change an outcome. `[simple.conditioned]` already owes the re-posing. A partner's size alone is not a cause: partners of radius 100–1000 m stall within ε.

**Confidence.**
- The final state: likely.
- The facts of the tree: sure.
- The wording of sentence 2: your call.

## For the orchestrator

**The (iv) sentence I sign** combines two of the other reports' wordings with mine:
- "The same holds of a refusal no predicate decided" from one: it bridges (iv)'s predicate heading.
- "Read at the value it stopped at, so its miss is definite only…" from the other: it is the shortest form.
- "Certainly lies on the refused side" from mine: it echoes (iv)'s own definition.
- I dropped my "ends as its undecided sibling does": (i)'s one-story rule already gives that.
- I would have it written, not left to Ev as a ruling: the tree reads the case two opposite ways, which shows the text does not say it today. Ev can still drop it, as the `## For Ev` above says.

**To file** (`geom-brep` program):
- The five definite endings in `SsiError::end` (`Unsized::Fit`, `SignCertain(None)`: `StepRefinementFailed`, `EndNotOnLocus`, `CrossingUnmatched`, `MarchShortOfFit`, the `Fit(...)` arms), against the foot's comment and sentence 2.
- `STEP_BUDGET_FLOOR_RECOURSE` (`ssi.rs:2350`) asserts "the arithmetic's floor, not the geometry's size" from a stall. It should name the stall and the last resort only.
- Refinement and the tube ladder running to their caps while reporting "Stalled".
- The foot row (`work/sectarms/a-chart-limb-1-foot-refuses-a-pose-far-from-the-origin.md`): close it by the observed stop, not by an acceptance relative to resolution.
- `closed_form_limb2.rs`'s 12 km fixture pins the false "shorter edges" story.
- Red on main: `recourse_roster::every_decided_name_is_read`, plus at 1e-12 `review_r1_rational_probes::probe_scale_extremes` and `probe_sphere_octant`.

**Relied on, not checked by me:**
- the measured figures (the placement table, the partner radii, "shorter edges" false), which come from the other reports' runs;
- that `Unsized::Fit` aborts with the defect ending past a build;
- that no door past a build runs a march (that search was not exhaustive).

**Ran nothing in any round.** No worktree; nothing running.
