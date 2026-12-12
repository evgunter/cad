## For Ev

**Decision (likely; all three reports now hold it).** Ratify two sentences for "Float rounding" (`crates/geom-core/README.md`). After "names the stop that ended it" they carry one clause, the arm clause, and no cause clause:

> "An iteration whose progress the spacing of floats ends stops on its own progress, read off its iterates; its refusal names the stop that ended it, on the arm the band gives what it stopped at. The spacing of adjacent floats at a coordinate is a fact about representable numbers, which a site may hold and compare exactly; a count of spacings standing for a computation's error is an estimate, which no site holds."

Nothing else is asked of you. The question beneath and the order both follow from what you have already ratified or said (below).

**Terms.**
- *Spacing*: the distance between adjacent floats at a coordinate; 1.1e-13 m between 512 m and 1024 m.
- *The floor*: the least ε a run is admitted at, 2e-13 m at K = 10.
- *Band*: within ε is "the same point", past K·ε is "definitely apart", and between is undecided. A refusal's *arm* is which of these its reading fell in.
- *March*: the untrusted `f64` tracer of an intersection curve.
- Newton *settles* each state onto both surfaces.
- The *residual* is how far off a state stays.
- A state is *kept* when the march goes on from it.
- *Certificate*: the `Interval` proof that runs afterwards.
- *Limb 2* halves a hull until its bound clears the band.
- The *foot* is a sample point projected onto a face.
- *Stall*: two rounds in a row that do not improve.
- *Re-posing*: reading a piece about a point of its own, by exact subtraction, instead of in far world coordinates.

**What the code holds.**
1. **March settle.** Newton keeps its lowest-residual state and stops at 1% of ε, on a stall, or at its cap. A state is kept when its residual is within ε.
 - Deleted: the predicted rounding (2 or 8 spacings), `SSI_SETTLE_MAX`, the refusal before marching, `SettlingUnresolvable` and its scale endings.
2. **March refusal.** A state not kept refuses carrying its residual: undecided up to K·ε, sign-certain past it. A caller such as the slab bisection reads only a sign-certain miss as "outside".
3. **Limb 2** stops on its existing stall and work stops, and its story says which one fired.
 - Deleted: its 16× rounding floor, its story factors 16 and 64, and "split the edge into shorter edges". That advice is measured false: the far half of an edge keeps the whole edge's bound.
4. **The foot and curve projectors** stop on their own progress, not at an absolute 1e-13 m, which is less than one spacing past 512 m.
5. **The certificate's refinement loop and its one-arc tube ladder** stop on the stall rule. Today they run to their caps, 8–10 s on far rows.
6. **Far-placed pieces are re-posed.**

**What the arm clause binds that nothing ratified does.**
- Ratified text binds the arm of a *named predicate's reading*:
- DESIGN `[verdicts]`: "K's headroom absorbs f64 rounding";
- `[tolerance.recourse]` (iv), on "a predicate's DEFINITE arms": "Definite means the reading certainly lies on a refused side".
- A stopped loop's refusal reads something else: the event "it did not settle", and that event is certain. Today the march's refusal of a step that will not settle (`StepRefinementFailed`) does exactly this. It carries the step length and no residual, and stands on the sign-certain arm.
- At a build that gives the last resort.
- Past a build (a body at rest, the import door) it ends "kernel or file defect". That is false of a state that only float spacing stalled.
- The clause says what such a refusal's reading is: the value the loop stopped at, read on the band. Since K's headroom absorbs rounding, a rounding stall then lands undecided, and `[tolerance.recourse]` gives its words: the last resort, and the note that it may indicate a kernel bug.

**Why no cause clause.** "Claims a cause only where an enclosure or an exact comparison shows one" forbids no refusal in today's tree that ratified text allows.
- The march's "move nearer the origin" is told from an estimate of rounding, which `[simple.conditioned]` forbids ("nothing charges, pads or estimates float rounding").
- Limb 2's stories read an `Interval` enclosure's width, so that clause would have let them through. What is wrong with them is the factors 16 and 64, and a lever ("split the edge") that its decision does not have. `[tolerance.recourse]` forbids that: "No refusal names a lever the decision does not".

**The question beneath needs no ruling.** A body in the box that refuses at an admitted ε only because of where it sits is the kernel's to fix.
- `[simple.conditioned]` (your PR 6329): "a formula or stored form that loses digits is re-posed or re-minted".
- You kept that principle on PR 8299 (2026-12-05): "with re-posing is good".
- Measured: read in world coordinates at 300–900 m, the worst state stalls at 0.5–4.4 floors. Read about a point of the piece, it stalls under 0.003 floors.
- Size alone is no cause: a partner of radius 100–1000 m with the piece at the origin stays within ε.

**The order follows from your PR 8299 answer:** a charge goes with its site's re-posing.
- So the march's stop lands with the re-posing of its door (the march's residuals and the certificate's readings) as one unit.
- Landing the stop first would cost seven in-box rows near the floor today's immediate "move nearer the origin"; four of them would wait 8–10 s for an undecided refusal.
- The cost of waiting: rows that certify under the new stop alone wait for the unit. Those are every placement at ε = 6e-13 and 1e-12 (a plane against a 1 m spline wall), and a cylinder against a sphere at 500 m and 1000 m at the floor.
- Items 3–5 refuse nothing that certifies today and land at once.

**Confidence.**
- The state and the order: likely.
- That the arm clause binds new ground: likely.
- Dropping the cause clause: likely.
- The wording is your call.

## For the orchestrator

**I am moved, and my round-7 argument is answered.**
- **My round-7 argument.** I said `[tolerance.recourse]` (iv)'s definition of "definite", together with `[verdicts]`, already makes today's sign-certain `StepRefinementFailed` a mislabel.
- **Checked at `origin/main`:**
- (iv) is headed "The rule binds a predicate's DEFINITE arms too" (`docs/DESIGN.md` line 673). Its definition is of a predicate's *reading*.
- `StepRefinementFailed` carries `step_meters` and no residual, so its reading is the stop event, which is certain.
- **Why that answers me.** (iv) binds the arm only once the residual is taken as the reading, and the code does not take it so. Choosing the residual is exactly what the clause adds.
- **The concrete refusal the clause forbids and nothing ratified does:** `StepRefinementFailed`'s `End::Unsized(Unsized::Fit, RefusedArm::SignCertain(None))` on a stall caused by rounding, read past a build as the defect ending. This is per the other report's trace of `Unsized::Fit`; I did not re-trace it.
- **The cause clause stays out.** Unchanged, and all three agree.

**No split remains.** All three reports now hold the arm clause alone.

**Relied on, not checked by me:**
- the placement table (`4e91ffa08a`);
- the re-posed stall under 0.003 floors and the partner radii (`11fcb8a706`);
- `Unsized::Fit`'s ending past a build;
- Ev's PR 8299 comment, which is an open-PR comment and not tree text.

**Ran nothing this round.** I read `docs/DESIGN.md` on `origin/main` with `git show`. There is no worktree and nothing is running.
