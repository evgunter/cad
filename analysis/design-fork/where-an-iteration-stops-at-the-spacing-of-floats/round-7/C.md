## For Ev

**Decision (likely).** Ratify two sentences for "Float rounding" (`crates/geom-core/README.md`), with one clause after "names the stop that ended it": the arm. Nothing else is asked of you. The question beneath and the order both follow from what you have already said.

> "An iteration whose progress the spacing of floats ends stops on its own progress, read off its iterates; its refusal names the stop that ended it, on the arm the band gives what it stopped at. The spacing of adjacent floats at a coordinate is a fact about representable numbers, which a site may hold and compare exactly; a count of spacings standing for a computation's error is an estimate, which no site holds."

**Terms.**
- *Spacing*: the distance between adjacent floats at a coordinate, 1.1e-13 m between 512 m and 1024 m. *The floor*: the least ε a run is admitted at, 2e-13 m at K = 10.
- *Band*: within ε is "the same point", past K·ε is "definitely apart", between is undecided. A refusal's *arm* is which of these its value fell in.
- *March*: the untrusted `f64` tracer of an intersection curve. Newton *settles* each state onto both surfaces; the *residual* is how far off it stays. The *certificate* is the `Interval` proof run afterwards.
- *Limb 2* halves a hull until its bound clears the band. The *foot* is a sample point projected onto a face. A *stall* is two rounds in a row with no improvement.
- *Re-posing*: reading a piece about a point of its own instead of in far world coordinates.

**What the code holds** (the same in all reports).
1. March: Newton keeps its lowest-residual state and stops at 1% of ε, on a stall, or at its cap. A state is kept within ε. The predicted rounding (2 or 8 spacings), the refusal before marching and its endings go.
2. A state not kept refuses carrying its residual: undecided up to K·ε, sign-certain past it.
3. Limb 2 stops on its existing stall and work stops and says which. Its 16× rounding floor, both story factors and "split the edge into shorter edges" go.
4. The foot and curve projectors stop on their own progress, not at an absolute 1e-13 m.
5. The certificate's refinement loop and tube ladder stop on the stall rule.
6. Far placed pieces are re-posed by exact subtraction.

**Why the arm clause.**
- DESIGN `[verdicts]` says a predicate's margin within K·ε escalates, and that K's headroom absorbs rounding. That is why the band's arm is right for a stall: rounding cannot read "definitely apart".
- But it binds predicates, and the march's own doc says it makes no trilean decision. Its refusal of a step that will not settle (`StepRefinementFailed`, `crates/geom-brep/src/ssi.rs:1684`) carries the step length and no residual, and is sign-certain by a comment.
- At a build that changes no words. Read past a build (a body at rest, the import door), a sign-certain arm aborts with "kernel or file defect". The clause forbids that, and as I read it nothing ratified does.
- If you read `[tolerance.recourse]` (iv) ("definite … whether the band, a number or a proof decided it") as covering every refusal, the sentence can end at "the stop that ended it".

**Why no cause clause.** "Claims a cause only where an enclosure or an exact comparison shows one" forbids no refusal in today's tree that ratified text does not already forbid.
- The march's "move nearer the origin" is told from a held estimate of rounding, which `[simple.conditioned]` forbids.
- Limb 2's "split the edge" reads an `Interval` enclosure's width (`CarrierNet::rounding`) and compares it, so the clause would have allowed it. What is wrong there is the factors 16 and 64 (a pad and a count of spacings) and a lever that does not work.

**Scale is not asked of you.** The question beneath is placement, and `[simple.conditioned]` answers it: a formula that loses digits is re-posed.
- A partner of radius 100 to 1000 m with the piece at the origin stalls at 0.09 to 0.62 of the floor, within ε at every admitted tolerance. This was measured on the settle alone, not the whole door.
- If a large form is later found to refuse, "Float rounding" already says a conic is held "about its centre or about a point of the arc it serves".

**The order follows from your PR 8299 answer** ("with re-posing is good": a charge goes with its site's re-posing).
- The march's prediction is such a figure. So the march's stop lands with the re-posing of its door (the march's residuals and the certificate's readings) as one unit.
- Landing the stop first is the "now" you declined. Measured on a plane against a 1 m spline wall at ε = 2e-13 and 4e-13, 300 to 900 m out: seven in-box rows trade today's immediate "move nearer the origin" for an undecided last-resort refusal, four of them after 8 to 10 s.
- The cost of waiting: rows that certify under the new stop alone (ε = 6e-13 and 1e-12 everywhere; cylinder against sphere at 500 m and 1000 m at the floor) wait for the unit.
- Items 3 to 5 land at once. By the letter of your answer limb 2's floor would wait too, but removing it changed no outcome in the suite, and the foot's stop certifies 20 rows that refuse today and loses none. Item 5 was not run.
- Feasibility, apart from the choice: the door's re-posing is not built. On seven pairs, 0 subtractions rounded, and the worst stall fell from 0.48–4.4 floors to 0.003.

**Confidence.** The state and the order: likely. The arm clause: likely; it turns on how far (iv) reaches. Dropping the cause clause: likely. The wording is your call.

## For the orchestrator

**What moved.** My clause does not change: the arm clause alone. What changed is its support, and I add a fallback: no clause at all if (iv) is read broadly.

**Check 1, the `[verdicts]` argument: holds in part.** Read at `origin/main` `11fcb8a706`.
- The cited sentence (`docs/DESIGN.md:530`) sits in the bullet on `f64` predicates. It gives the reason a stall's arm is the band's, but its subject is a named predicate's margin.
- `StepRefinementFailed { mode, step_meters }` carries no residual. Its ending is `End::Unsized(Unsized::Fit, RefusedArm::SignCertain(None))`, as is `MarchShortOfFit`'s.
- `Unsized::Fit` (`crates/geom-brep/src/recourse.rs`, `standing` and `recourse`) gives the last resort on every arm at a build. Past a build it gives `Err(Aborts)` and the defect ending on a sign-certain arm.
- So the clause's bite today is past a build only. I did not trace which at-rest door marches.
- The slab bisection reading every failed settle as "outside" is the in-build face of the same fiat.

**Check 2, my own three-way argument: holds.**
- `CarrierNet::rounding` (`crates/geom-brep/src/carrier_net.rs:569`) is the widest `Interval` control enclosure before the Taylor remainder.
- `kernel_limit_end` (`recourse.rs`, near line 1200) compares the bound with 16 times that width, and the width with 64·extent·2⁻⁵². All three of its stories narrate from an enclosure's width, so the cause clause permits each.
- "No refusal names a lever the decision does not" is `DESIGN.md:694`. The `[tolerance.recourse]` row at `DESIGN.md:324` says a failure's "words are rendered from" its carried data, which answers "it governs levers, not narration".
- I found no refusal on main that the cause clause forbids and ratified text does not.

**Scale.** I do not take "a large partner is owed re-minting now": nothing measured refuses. The conic text covers it if one does. The gap is that no march row was run with a large partner; all figures are from the one-direction Newton stand-in.

**Order.**
- PR 8299 is open, and its two sentences are not in the tree. Ev's answer is a comment there (2026-12-05), not ratified text.
- Its Decision 1 wording ("nothing at `f64` holds a rounding bound") covers `SSI_*_NOISE_ULPS`.
- If Ev's answer is read as reaching only charges on a `Margin`, the order becomes the one live question to put to Ev.

**Not checked this round.** Provenance of `[verdicts]` line 530 and of (iv); whether the at-rest gate ever reaches a march; the unit's size.

**Ran nothing this round.** Read-only `git show` and `git grep` on `origin/main`. No worktree exists and nothing is running.
