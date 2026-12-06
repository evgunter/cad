## For Ev

Terms: the *record* is the `f64` evaluation, where the gates ran. A *step* is one node of it (an extrude, a Boolean). A *tangent bundle* is the typed object: a finished body from the record, held, with a tangent to it.

**1. Z is not a better fit than Y. (likely)**
- Z (a step runs once at dual numbers, splits off a base, gates it at `f64`) is by construction inside the sensitivity run. But the body the user is looking at is the one their ordinary `f64` evaluation finished. Z finishes a second body with the same bits, and the sensitivity is then *of Z's body*, equal to the user's only by determinism. That is "its original body is over there" again, moved up one level.
- It would be by construction throughout only if every evaluation ran at dual numbers, sensitivities asked for or not.
- "The passes share one base, gated once": every pass after the first recomputes the numbers and has to be matched to that base by a check. That is Y, with the first pass called the record. The difference between Y and Z is only this: do the base's numbers and the tangent come out of one run of the arithmetic (construction), or two (a check)?
- So Y: its base is the body the user's own evaluation finished.

**2. Where a step gets "the record's result for that step". Same state, said more exactly. (likely; unsure on the mechanics)**
- The object is the `f64` evaluation itself, owned by the evaluation service. A sensitivity pass is a walk over *its* nodes. It is not a second evaluation of the document with the record handed in beside it.
- What says a tangent's step and its base are the same step: the bundle is made only by the pushforward of a node of that evaluation, and holds that node's body itself. Its operands must be bundles holding the very bodies that node's operands are (the same held object, not equal numbers). Another evaluation of the same document has other bodies, so its bundles do not fit.
- Consequence: the build-identity check (document version, parameter bits, tolerance, parts) has nothing left to compare. No second evaluation exists to be mis-paired.

**3. A mismatch at the lower is a kernel defect, not a refusal. I expect we can hold one answer.**
- It is not reachable by input: the same inputs give the same bits, so a mismatch means determinism broke at that step. That is `[failure.taxonomy]` row 5 (a kernel bug detectable only by re-derivation): an assertion, which this workspace keeps on in release builds.
- The caller of a sensitivity does nothing with it and is offered no recourse; no sensitivity is given, and the message names the step.
- Row 0 (make it unrepresentable) is answered by the lower being the bundle's one constructor.
- I would accept a typed refusal instead if the other designer prefers it, provided it is marked a defect and carries no recourse. Today's end-of-run `MeasuredValueDrift` refusal goes either way: nothing is left for it to catch.

**The text I would sign (if the probe passes).**

**DL3**, replacing from "A dual keeps its values: each number is a value and its tangent, paired by construction" through "Content keys stay the memo's business." (this covers "Nothing pairs the two evaluations node by node"):

> A dual run keeps no body. What passes from one step to the next is a tangent bundle: the body the base-scalar evaluation finished at that step, held, with a tangent to it. The bundle has one constructor, the end of a step's pushforward. The step lifts its operand bundles to dual numbers, runs the same generic door, and lowers the result onto the base evaluation's body for that step: every value is compared bit for bit with that body's, and the tangent is kept. Dual numbers exist only inside a step. A sensitivity pass is a walk over the nodes of the base evaluation, so a step with no finished body there has no pushforward, and no second evaluation exists to be paired with the first. A mismatch at the lower is a determinism break at that step: a kernel defect, announced as one, with no recourse. The measure reads value and tangent from the bundle; the dual is never read as a shape, because it is never kept as one.

DL3's heading, "validation is the value lane's job, already done", stands.

**DESIGN `[scalars]`**, replacing "so a dual's finished body is a replay's, tier 2 alone, with no verdict to read ([topology.tiers]);":

> so nothing at a dual is finished and no gate runs there: a dual exists inside one step of a sensitivity pass, between a lift from finished bodies and a lower onto one (DUAL-DESIGN DL3);

**DESIGN `[topology.tiers]`**, replacing "At a scalar without certification rights the finished type is a replay's: tier 2 alone, carrying no verdict, and nothing that reads a verdict accepts it.":

> A scalar without certification rights has no finished type and no gate. A door generic in its scalar takes the scalar's operand: the finished body where the scalar certifies; at a dual, a body lifted for one step, which claims nothing.

**If the probe fails**, one sentence for all three places: "A dual run keeps a dual body between steps, which claims nothing and passes no gate; it runs a step only where the base evaluation built one, and that it runs only so is held by the evaluation door's bound, a CI gate over production code and one test door."

**Differences I would accept:** "record" for "base evaluation"; a typed defect in place of the assertion (point 3); the walk in point 2 left out of DL3 if the other designer wants the record handed to the step, though I would then keep the build-identity check in the text.

## For the orchestrator
**What M27 does not ask that the build condition needs.**
- Point 2: whether a pass can be a walk over the record's nodes. Q0 asks what `evaluate_recorded` holds per node; it should also ask whether a node's operand bodies are reachable *as the same held objects* the operand nodes hold, and whether anything a dual step needs is not a node of the record (the guided profile elaboration: `ProfileLaneReplay`; parts entered per instance).
- The memo. DL2 keys a dual node by both channels; under Y the key would be the base node plus tangent bits. Whether cross-pass reuse survives is not asked.
- Moves. A finished body moved by an isometry stays finished without a gate; a bundle's move should be the record's moved body plus the moved tangent, with no lift. Not asked.
- What a step lowers when its result is not one body: several parts of a split, a measure's number, a value node. Q1 says "a node's value"; Q2 should list these kinds.
- Q5 should also answer point 1 above: whether the user's own `f64` evaluation would still exist beside a base gated after the split.
- I did not re-read ERROR-DESIGN E10 beyond its heading (reporting and persistence); my point 3 rests on `[failure.taxonomy]`. If E10 says something about drift reporting, check it against point 3.
- The `[scalars]` sentence sits inside a parenthesis about `CertifiedEnclosure`; the replacement keeps the clause's grammar but the lane that edits should read the whole bullet.
