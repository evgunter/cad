ROUND 2 A: a-reached-cap

Read at origin/main 594c3d177. Nothing was run. I confirmed B's `carrier_image` finding in the code (`for pressed in [false, true]`, the second build entered only when the first refused at its cap after landing on a side). B's PR numbers (9475, 9813) I take from B; I could not read them.

## What moved me, and which of my arguments is answered

- **The fact and the claim are two things, and I had tied them.** I said a loop with no floor should not mint the refusal, and admitted no type prevents it. B's counter mints its token wherever it runs dry, and that is right: "the work ran out" is a fact at every such loop. What a floorless loop may not do is *claim* that more work answers. So the token is universal (B), and the standing is the claim (my point, question 1). My worry about an unpreventable mint is answered.
- **Three stops, not two.** B separates a *floor* (finer work says nothing new: the decision's own ending, usually a margin in band) from a *stall* (the bound stopped improving: a limit of the method). I folded the first into "a reading definite in the band" and called the second a floor. B's words are better and I use them below: floor, stall, cap.
- **The factor is an argument of the call.** I wrote "beside ε". ε's holder is a once-per-run lock (`tolerance.rs`, `GLOBAL: OnceLock`), and a person raises the factor in order to try again in the same run. Conceded (question 2).
- **The document.** B's reason (no answer depends on it) settles what I left unsure, with one condition from question 4.
- **Row number 6**, so existing row numbers keep their meaning, and **the `[loud-failure]` bullet**: both adopted.
- **`TRIM_IMAGE_SPANS`**: withdrawn as my example of a cap known in advance, since B reports Ev approved deleting it.

I hold my answer on question 1, and on one thing B is silent about: a weaker value handed back because a cap stopped a loop (question 4).

## The seven questions

**1. A loop with no floor yet.** The case in the question: a piece walk spends its budget on a reading in the band.
- Under B's standing the person reads "not decided; stopped at 4096 pieces. Recourse: raise the work limit". That is false to the person: no factor decides it, and each retry costs the factor again. It is also false to a script that doubles and retries, which has no stopping rule but its own.
- Under mine they read "ran past its budget of 4096 pieces. Recourse: loosen the tolerance, as a last resort; this may indicate a kernel bug". For this reading both clauses are true: a coarser band settles it, and a missing floor is a kernel defect by the rule both reports agree on.
- Mine is false in the other case: sound, merely large input in a floorless loop is told to loosen when more work would do.
- Which case is real: `bisect.rs`'s own measurement has answering walks reading at most 367 of 4096 pieces, and its only known exhaustions are two readings in the band. So B's falsehood is the known case and mine is the rare one. Mine also fails toward a report, which is how the floor gets written.
- Reconciled form: the kernel-limit refusal carries B's token as its payload, so every door can still ask "did this stop at a cap, and which". Each floorless site carries a marker and a tracker row. Giving it a floor changes its standing in one line. Confidence: likely.

**2. Where the factor is stated: an argument, as B says.**
- **Signatures.** A function that takes the factor claims "I may refuse for want of work", which is true of exactly the functions on a path to a counter. So the cost is also the documentation. It does not belong inside `Band` (3642 `band: Band` parameters): a band is a tolerance, and a memo keyed by it would then key on work.
- **Depth.** The factor is read only where a question's counter is made. Below that, loops take the counter, not the factor (one question, one counter, already ratified). So it travels from a public door down to the question's door and no further.
- **Time.** None at run time.
- **When a person raises it.** Every answer already computed is kept, because no answer depends on the factor. What is computed again is each refusal that stood on a spent cap, and whatever waited on it. A stored refusal of that kind is not a fact about its inputs, so it is not stored (B's "or not stored"; I would not key it, to keep one rule).

**3. The document: left out.** Someone else opens a model that built at factor 4. At 1 they see, quickly, a refusal that names the question, the work allowed and the recourse. They raise the factor and it builds to the same bits.
- That is right: the document says what the model is, and the factor says how long this reader will wait. Recording it would make the opener pay the author's wait unasked.
- It is right only if question 4's rule holds. Where a larger factor could change an answer, the factor would be part of what the model is, and would have to be recorded as ε is.
- A script sees a standing it can test, then raises and retries.

**4. Ladders and fallbacks.** Three rules keep the invariant.
- **A capped rung is kept, never passed.** The ladder's existing rule then does the work. Where any rung's answer is the one answer (`Answering::Any`), a later rung answering gives the answer the capped one would have. Where which rung answers chooses the answer (`Answering::First`, several can), the site already refuses at its first kept rung.
- **A value a cap cut short may be decided on, never built with.** A weaker sound value read by a decision gives the same decision or a refusal. One that enters the result changes the result.
- **A number that feeds a construction is a setting, and the factor does not scale it.**

Sites where a larger number changes an answer today, or may:
- `carrier_image`'s second build (B's finding; confirmed).
- SSI node grading (`NODE_GRADES`, `NODE_SETTLES`: fewer knots, or the node's centre used) and the mesh's `MAX_PIECE_ASKS` (more chords). These are settings.
- `census.rs` `RECORDING_PASSES`: on the last pass, touches stay findings instead of being recorded. Unsure which it is.
- `curve_pair/pose/window.rs`: a spent walk has the root polished "as if no meeting had been found". Unsure.
- `min_separation` hands back a wider bracket. That is honest only if the bracket carries its stop, as a measurement's enclosure does.
- `sym`'s freezing budgets: B and I both left this unchecked.

The check that finds the rest: run the suites at half and at twice every cap, and compare the bits of every answer present in both.

**5. Rank: first, as B has it. Likely.** Its recourse changes nothing in the model and gives up nothing asked for. Ahead of "no way through yet", which is false while more work might answer. Ahead of a margin in band, which would send the person to change geometry or ε that they may not need to change. If the extra work then ends in the band, they are told so then. B's measurement would confirm it.

**6. What was reached.** Not in the token, as B says: progress has no meaning common to all questions. It is carried by the question's own refusal, beside the token, wherever the loop narrows a value: the enclosure, the bracket, the lowest bound. It is typed as that value and says whether it is certified or sampled. A walk that narrows nothing carries nothing. It has one use beyond telling: `[tolerance.recourse]` (iv) reads it, and where it is certainly on the refused side the refusal is the decision's, not a cap's.

**7. The words.** The last sentence of the `[failure]` text is the detail; everything else binds.

`[loud-failure]`, a fourth bullet (B's):
> - **a question still open when its allowed work ran out** gets a typed refusal that names the limit. It says nothing about the input.

`[failure]`, replacing "Every traversal is bounded":
> **Every traversal is bounded, and its bound is not what ends it.** A question that refines until it resolves ends by itself: it answers; or it reaches its *floor*, where finer work could tell it nothing new, and ends as its decision does; or it *stalls*, where its bound stops improving, and ends as a limit of the kernel's approximation. Beside those it states one bound on its work, its *cap*. Stopped there it refuses as a cap reached, naming the cap. Raising a cap can turn a refusal into an answer and never one answer into another: a number that changes an answer is part of the construction and no cap, and a value that a cap cut short is decided on and never built with. *Today's means:* each cap is a constant in its question's own unit, named on its design page, times one factor that the call states.

`[failure.taxonomy]`, a new row 6 (B's), with one bullet:
> | 6 | Reachable by input, **undecided when the allowed work ran out** | typed error, standing `Refusal::Capped` |
> - **Row 6 is not row 2**: more work reaches it. A floor is row 1's, on its decision's lever; a stall is row 1's precision limit.

`[tolerance.recourse]`, a new bullet ahead of *Loosen* (B's, with my clause):
> - *Raise the work limit*: where a cap was reached. It gives up nothing the run asked for. It is offered with the question's own lever where there is one, and never with loosening the tolerance.

`[tolerance.measure]`: "each state a fixed constant" becomes "each state a constant, times the call's factor". The last bullet becomes: "A deciding predicate still undecided at the budget is a cap reached, and one undecided where refinement stopped paying is the one quadrature refusal; each carries the enclosure."

`crates/geom-core/README.md`, "Which ending a refusal offers": the same row. `KERNEL_LIMIT_LAST_RESORT`'s doc drops "a quadrature budget spent".

## The plan

**Unit 1, right by itself: the form, and the loops that already tell a stall from a cap.**
- `geom_core`: the counter, its token, the factor's type, `Refusal::Capped` and its ending, and the rank.
- `bisect::Budget`, `bisect::Exhausted` and `descent::Work` become the counter.
- The loops already on `descent` move to the standing: the offset fit's `WallReached`, limb 2's `HullStop::Work`, limb 3's cover.
- The factor is threaded from the public doors to those three and no further.
- The DESIGN text above lands with it.
- Every other site keeps today's words. Its refusal gains the token as payload, and it gets a marker and a row.

**Later units**
1. The image: breaks taken whenever the path lands on a side (B's fix), its floor split from its cap, then the standing. This is SSIEDGE's first user.
2. `bisect` takes its floor as a required argument, and its walks move from kernel limit to the standing as each gets one.
3. The merged sites split: the quadrature refusal, `ruling::spent_on`, and the `Resolution` and `RunFloor` arms that sit inside budget enums.
4. The SSI and clearance arms.
5. The fallback census under question 4's rule, with the half-and-twice check kept as a suite row.
6. The public surface: the evaluation options, Python, and the viewer's retry.

**What unit 1 undoes if Ev rules against me**
- On question 1: nothing. The marked sites change standing, one line each.
- On where the factor comes from, or on a setting per cap: the counter's constructor keeps its shape, and only what is passed to it changes.
- On the document: a field is added, and nothing is removed.
- On rank: one function.
- On the standing itself: the standing and its ending come out, and the counter and token stay.

## Final state

A loop that refines until it resolves ends by itself: at an answer, at its floor, or at a stall. One counter bounds its work. Only that counter can say the work ran out, and it says so with a token naming the cap. Where the loop has a floor, a spent counter stands as a cap reached. That standing ranks first, blames nobody, offers "raise the work limit" with the question's lever, and carries what the question narrowed to. Where the loop has no floor yet, the same token rides a kernel-limit refusal until the floor is written. The factor is one number that each call states. It scales every kernel-owned cap, is absent from the document, and cannot change an answer, because a capped rung is kept, a value cut short by a cap is never built with, and every number that feeds a construction is a setting that the factor leaves alone.

## For Ev

1. A search that has run out of its allowed work, and that the kernel cannot yet tell from one that would never finish: should it say "allow more work", which may be futile, or "a limit of the kernel, possibly a bug", which may undersell a large sound model? (I recommend the second, until that search can tell.)
2. Should a number that only ever decides whether there is an answer be the only thing called a cap, with every number that changes an answer fixed as part of the construction? (Both designers: yes.)
3. May a result ever be built from a value that a cap cut short, or must it be refused? (I recommend refused; this is the new rule in the text.)
4. One work factor for the run, not a setting per search? (Both: yes.)
5. Should a document remember the factor it was built at? (Both: no. Someone opening it at a lower factor gets a refusal that says so.)

Logged, not asked: the type names, the rank, and that the factor is an argument of each call.
