## For Ev

**Decision (likely).** Ratify two sentences for "Float rounding" (`crates/geom-core/README.md`). The first carries one clause after "names the stop that ended it": the arm the band gives.

> "An iteration whose progress the spacing of floats ends stops on its own progress, read off its iterates; its refusal names the stop that ended it, on the arm the band gives what it stopped at. The spacing of adjacent floats at a coordinate is a fact about representable numbers, which a site may hold and compare exactly; a count of spacings standing for a computation's error is an estimate, which no site holds."

One line is left for you to rule on, and it decides whether that clause stays:

> **Does `[tolerance.recourse]` (iv)'s "'Definite' means the reading certainly lies on a refused side" govern every refusal that carries an arm, or only a predicate's arms?** If every refusal, end the sentence at "the stop that ended it". If only predicates, keep the clause.

**Terms.**
- *Spacing*: the gap between adjacent floats at a coordinate's size, 1.1e-13 m between 512 m and 1024 m.
- *Band*: within ε is "the same point", past K·ε is "definitely apart", and between is undecided.
- *Arm*: which of those three a refusal stands on. *Sign-certain* (definite) means the refused side is certain.
- *March*: the untrusted `f64` tracer of an intersection curve.
- Newton *settles* each state onto both surfaces, and the *residual* is how far off a state stays.
- A state is *kept* when its residual is within ε.
- *Stall*: two rounds in a row with no improvement.
- *Past a build*: a door that reads a stored body (one at rest, or at import) rather than one being built.

**What is agreed and goes in with the code** (the same in every report).
1. **March.**
 - Newton keeps its best state and stops at 1% of ε, on a stall, or at its cap.
 - A state not kept refuses with its residual: undecided up to K·ε, sign-certain past it.
 - The predicted rounding (2 or 8 spacings), `SSI_SETTLE_MAX`, the refusal before marching and its endings go.
2. **Limb 2** stops on its existing stall and work stops and says which fired.
 - Its 16× floor, the 16× and 64× story factors, and "split the edge into shorter edges" go.
3. **The foot and curve projectors** stop on their own progress, not on an absolute 1e-13 m.
4. **The certificate's refinement loop and tube ladder** stop on the stall rule.
5. **The order.**
 - The march's stop lands together with its door's re-posing (reading far pieces about a point of their own), per your PR 8299 answer.
 - Items 2 to 4 land at once.

**Why the clause matters, and why the ruling is one line.**
- **What happens today.** The march's refusal of a step that will not settle, `StepRefinementFailed`, stands on the sign-certain arm by a code comment ("settling a coordinate scale cannot resolve refuses first"). It carries no residual.
- At a build, its words are the last resort either way.
- Past a build, a sign-certain arm aborts with "kernel or file defect", which is false of a state that rounding stalled.
- The slab bisection's reading of every failed settle as "outside" is the same fiat inside a build.
- **What ratified text says.**
- `[verdicts]` explains why the band's arm is the true one: K's headroom absorbs `f64` rounding, so a stall caused by rounding can never read "definitely apart". But its subject is a named predicate's margin.
- `[tolerance.recourse]` (iv) is headed "The rule binds a predicate's DEFINITE arms too", and then defines "definite" for "the reading".
- **The two readings.**
- *Broad:* the definition governs every refusal the code labels with an arm, as the march's is (`RefusedArm::SignCertain`). Then today's label is already a breach, and the clause would state the rule a second time, which `[one-way.places]` counts as a defect.
- *Narrow:* (iv) governs predicates, and the march's own doc says it makes no trilean decision. Then nothing ratified binds the arm of a stopped loop's refusal, and the clause is what does.
- **Lean:** narrow, from (iv)'s heading. Either ruling gives the same code; it only decides where the rule is written.

**Not carried: a cause clause** ("claims a cause only where an enclosure or an exact comparison shows one"). Every false story in today's tree is already forbidden elsewhere:
- "move nearer the origin" is told from an estimate of rounding, which `[simple.conditioned]` forbids;
- "split the edge" names a lever the decision does not hold, which `[tolerance.recourse]` forbids;
- the one exact spacing comparison, `SweepFloor`, is admitted by the second sentence.

**Confidence.**
- The agreed state and order: likely.
- That the difference reduces to (iv)'s scope: sure, read on `origin/main`.
- Which reading is right: unsure. It is yours.

## For the orchestrator

**Not moved on the clause.** I hold the arm clause, as one of the other reports does. The other report, which reads (iv) broadly, does not answer the scope question: (iv)'s heading limits it to "a predicate's DEFINITE arms", and a definition inside a rule binds only what that rule binds.

**Taken from the report that keeps the clause:** the fallback ("if (iv) is read broadly, end at 'the stop that ended it'"). That makes the split rulable in one line.

**My round-7 argument stands, narrowed.** I had said the arm clause binds what nothing ratified binds. That holds under the narrow reading only, and I now say so.

**Checked on `origin/main` this round:**
- `docs/DESIGN.md` `[tolerance.recourse]` (i) to (iv), and (iv)'s heading and definition;
- `[verdicts]`'s headroom sentence (from earlier rounds).

**Taken from the report that ran the trace:** the march's ending code path, `End::Unsized(Unsized::Fit, RefusedArm::SignCertain(None))`, giving `Err(Aborts)` and the defect ending past a build. I did not re-trace it. Nor did I trace whether any door past a build reaches a march. If none does, the clause's only effect in today's tree is on the arm label and the slab bisection.

**Ran nothing.** No worktree; nothing running.
