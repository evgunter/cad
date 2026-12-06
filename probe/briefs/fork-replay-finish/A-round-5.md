## For Ev

**Agreed: Y, in the form below. Everything here is conditional on the lift-and-lower probe passing (likely).**

Terms:
- **Record:** the `f64` evaluation, where the gates ran.
- **Step:** one node of the evaluation, for example a Boolean.
- **Tangent:** the record's finished body for a step, held, together with each of its numbers' derivative along the seeded parameter.

**1. Z (run each step once at dual numbers, split the result, gate the base at `f64`): Y fits your sentence better (likely).**
- If each pass gates its own base, the same bits are gated once per parameter.
- If the passes share one gated base, every later pass's base has to be matched to it. That is Y with the first pass playing the record, and a worse record: a base made at a dual carries none of the certificates an `f64` build mints at its doors, so it would need certifying again from nothing.
- In Z the base is also produced by dual arithmetic and then handed to a gate. That is the projection designers withdrew on PR 5689 because it reads as a dual entering certification.

**2. Where a step gets the record's result: from the evaluation it extends, not from a second one handed in (likely; the same state as Y, said exactly).**
- A sensitivity pass is a method of the record's evaluation. It walks the record's own nodes and stores its tangent in the node slot that holds the base.
- The tangent type has private fields. Its only constructor is that walk's lower. It can hold only the body of the slot it was made in.
- So a tangent and its base are the same step of the same evaluation by construction. There is nothing to look up, no document identity to compare, and no "other evaluation of the same document" to confuse it with.
- This is the "structural pairing" from PR 5689 that was dropped after your "why does it still need to find its anchor". With your round-4 sentence it is now the point: one bundle, matched where it is made.

**3. A mismatch at the lower is a kernel defect, not something an input can reach (likely).**
- The pass and the record read one document in one object. No fused operations (`[scalars]`) and value-part decisions make every value bit a function of the inputs alone, so a differing bit is a determinism bug.
- It is announced, never swallowed: `[failure.taxonomy]` row 4, observed in a branch and named with its step and field.
- The caller of a sensitivity does nothing with it except report it. It is not a parameter's forfeiture (E9), because the input is fine.
- If the other designer types it as a kernel-family refusal ("a kernel defect; report it", as the `f64` finish types `JoinableVertexAtRest`) rather than a panic, I accept that difference.

**The text I would sign.**

DL3, replacing from "Nothing pairs the two evaluations node by node" through the build-identity sentences after it:

> A sensitivity pass extends the base-scalar evaluation of record; it is not a second evaluation beside it. At each node the record finished, the pass keeps a tangent: the record's own finished body at that node, held, with the derivative of each of its numbers along the seeded parameter. A tangent is made in one place, the end of the node's dual step. The step lifts its operands (the record's finished bodies at the operand nodes, with their tangents) into dual numbers, runs the node's generic door, and lowers the result onto the record's finished body at the node: each value half is compared bit for bit with the record's and dropped, and the tangent is kept. A mismatch is a kernel defect, announced with its node and field. A pass runs no node the record did not finish. Dual numbers exist only inside a step: no dual body is kept, finished or handed between steps. The pass walks the record's own nodes and each tangent holds its base, so the pairing is by construction and nothing is looked up.

DESIGN `[scalars]`, replacing "so a dual's finished body is a replay's, tier 2 alone, with no verdict to read":

> so nothing at a dual is finished: a dual step runs no gate, and what a dual run keeps between steps is a tangent held with the record's finished body (DUAL-DESIGN DL3)

DESIGN `[topology.tiers]`, replacing "At a scalar without certification rights the finished type is a replay's …":

> Only a scalar with certification rights has a finished type. A dual has none: inside a step its operands are lifted from the record's finished bodies and its result is lowered onto one (DUAL-DESIGN DL3), so no door at a dual takes or returns a body of its own standing.

If the probe fails, which you would rule on now, once:

> If a step cannot be lifted from and lowered onto the record's bodies, a dual run keeps a dual body between steps, named for what it is (not finished, no gate), held to the record by the evaluator running no node the record did not finish, by the CI gate over production and test code, and by one test door.

**What I would accept differing:** the wording; whether the lower's mismatch panics or is a kernel-family refusal; and whether the tangent's storage is a parallel table or a body at a tangent-only number. That last is for M27's Q0 to answer.

## For the orchestrator
What M27 does not ask that the build condition needs:
- (a) **Inner finishes.** A door's own internal finishes at a dual, such as a Boolean finishing its pieces: under Y they run with no record body to lower onto. Does any door read, inside a step, something only a finished operand would have given it, or a certificate the lift drops? Q2 asks about operands *between* steps, not about the door's own intermediates.
- (b) **Parts and the product.** The record's per-part builds and placed instances: does a pass extend a part's evaluation as it extends the top document's, and does a lift read across that boundary?
- (c) **The memo (DL2).** What a tangent's memo key is once the value channel is read from the record rather than computed.
- (d) **Q0 should also say whether a pass can be a method of the record's `Evaluation`,** taking `&Evaluation<f64>` and owning its tangents, without a second `Evaluation<Dual64>` existing at all. Point 2 above rests on that.

Nothing new was run this round.
