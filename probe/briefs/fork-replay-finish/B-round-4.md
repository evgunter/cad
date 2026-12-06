## For Ev

**The difference, in your two sentences.** "Base" below always means the body the gates actually finished (the `f64` build's). A "step" is one door of the build.

**State X (the other designer's lean): a dual body between steps.**
- The typed object bundles, per number, a value and its tangent. That pairing is matched by construction: one arithmetic made both.
- But its base is a *second computation* of the finished body's numbers. The finished body itself is over there, in the `f64` build.
- The two are matched by determinism only (same inputs give the same bits). The checks: the inputs are compared once, and one measured number is compared at the end. A drift that leaves that number unchanged is not caught.
- Produced by any dual run of any door. Production code is held to the recorded path by a bound and a CI gate; test code by a test door.
- So X *is* "here's a dual body, its original body is over there". The pointer is implicit: identity of inputs.

**State Y (my lean): a tangent bundled with the finished body.**
- The typed object bundles the finished `f64` body itself (held, not copied) with a tangent to it.
- Produced in one place: the end of a dual step. The step lifts its operands to dual numbers, runs the same generic door, and lowers the result onto the `f64` build's result for that step. Nothing else can make one, test code included, since making one requires a finished body.
- Matched by a check at that one place: every value bit against the finished body's; a mismatch refuses typed, naming the step. After that nothing can drift: the object holds its base.
- "Over there" exists only during production: the step is handed the `f64` result for the same step by the evaluator. That is the correspondence the other designer objects to.

**Neither is fully "matched by construction".** X is by construction per number, but with the wrong base. Y has the right base, matched by a check where it is produced. A state that is by construction throughout would be:

**State Z: the step gates the base it just computed.** The step runs once at dual numbers, splits the result into a base body and a tangent, and runs the gate at `f64` on that base. No other build exists to match against, so nothing can drift and no correspondence is needed.
- Cost in the final state: the gate runs in every sensitivity pass, on the same bits each time, unless the passes share one base.
- Unsure it can be built: geometry made at a dual carries no certificates, so the base would have to be certified afresh at `f64` after the split.

**Does your statement move me?** It confirms the direction: bundled with the real base, produced in one place. That is Y or Z, not X. (likely)

**Recommendation: Y (likely).** It gives the bundle you describe, with a check standing where "by construction" would be, and it does not gate the same bits once per pass.
- What would change it: if a check at the production site is not enough for you and it must be by construction, then Z, and the first question is whether a base split from a dual step can be certified at `f64`.
- If the lift-and-lower probe fails on the corpus (something a later step reads cannot be recovered from the finished body plus tangents), Y cannot be built and I fall back to X with its three guards.

## For the orchestrator
- I expect to be able to sign one DL3 text if the other designer moves to Y; I cannot sign X's "reads nothing else of the record" as the end state.
- The other designer's point that a dual body still exists inside a step is right and conceded: Y changes its lifetime and what may be handed between steps, not whether dual numbers exist.
- Z is my round-0 state 5 (finish the value projection) seen again through Ev's sentence. I rejected it then on repeated certification per pass; that objection stands and is stated above. Fork row 196 records an earlier designer withdrawing the same idea ("no body map, edges only via certifying doors").
- In Y the "f64 build's result for that step" can be the same evaluation object the passes extend, rather than a separate record handed in beside them. Worth putting to the other designer: it removes "a second evaluation over there" from Y's production step too.
- Nothing new was run this round.
