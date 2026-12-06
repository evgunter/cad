## For Ev

**One question, and I sign the other designer's wording of it.** Terms: a *plain build* is an ordinary `f64` evaluation with no derivatives; a *sensitivity request* asks how a measured value moves with each toleranced parameter; a number's *base* is its value with the derivatives removed.

**Yes or no:** a sensitivity request always makes its own single build, in which each number carries its value and its derivatives. Each time a body is finished, the values are copied out as a plain body and checked exactly as any plain body is. You get that checked plain evaluation with the derivatives kept beside it; the derivative-carrying body is never called finished. The request ignores a plain build you already hold. Its measured cost against today's is reported to you and the plan does not depend on it.

I withdraw the "beyond twice today's comes back to you" threshold from my last report. You did not ask for one.

## For the orchestrator

**1. What moved me.**
- *Slot count.* The other report is right: n = 1 is 20 of 29 requests, and a fixed four slots pays four tangents for one. The tangent as a type parameter of the dual is also the general form, of which today's one-slot dual is an instance. I take it.
- *Time.* Reported in the unit's PR and nothing else. My 2× was a threshold Ev never asked for.
- *DL5.3.* I was wrong. I had quoted a different phrase and had not read the two sentences. Read now (geom-core README on main, "DL5.3 — where a dual is admitted"): "the finding is the base evaluation's (DL3), and a dual pass does not make it again" and "a dual takes the one its base build took" both name a separate base evaluation that the state removes. So does a third the other report missed: "…it holds no certificate, and its refusal is the base build's."
- *DL1.* I take the other's one phrase and drop my added sentence (DL3 says it) and my edit to "transports derivative data alongside".
- *Not answered in the other report:* what the copy does with certificates other than an edge's. See 3.

**2. The differences of substance.**
- *Slot count:* the tangent is a type parameter, compiled at a small set of counts; a request uses the smallest at least n, and ⌈n/K⌉ builds beyond the largest. Which counts is the unit's.
- *Time:* reported, no threshold.
- *DL5.3:* three sentences move (text below).
- *DL1:* the other's phrase only.
- *Where a failing edge is refused:* true, and it belongs, in one sentence. Read: `impl AtRestPolicy for f64`, `attach_edge` calls `policy_lane::certifying_attach` and returns `CertifyError` from inside the door; `impl AtRestPolicy for geom_core::Dual<T>`, `attach_edge` calls `policy_lane::minting_attach` (both `topo/src/props.rs`). So in a dual build the refusal comes from the finish's base copy, as a gate finding, not from the door as a door error. A reader comparing the two builds will meet it.
- *Who else builds at a dual:* the text should make true that a request handed a dual evaluation reads it and builds nothing, and that the evaluation states which parameter each slot carries. That keeps the editor's policy open (the other report's (b)) without writing it. Handed none, the request builds one.

**3. The unchecked items, checked now.**
- *The pair as a door's operand without changing `FinishedBody`'s items:* by reading, yes. The trait (`topo/src/finish.rs`, `pub trait FinishedBody`) requires `Deref<Target = Body<Self::Scalar>>` and the items `Scalar`, `into_body`, `records`, `try_recite`, `moved_by`, `MOVE_LOGS_ITS_ASK`, `moved`, `mirrored`. A pair derefs to its dual body; `moved_by` moves the dual body by the isometry and the base by its value (`RigidMotion` is among the types today's maps reach, per the probe). Not compiled. The trait's *name* says "finished" of the pair; renaming it to the operand is decision 1's and the unit's.
- *That the base gate trusts nothing in a copied pcurve certificate:* **the text must not claim it.** DESIGN's at-rest row says the opposite of the gate in general: "a certificate is a fact about its support and is read wherever that support is bit-identical and derived wherever it is not … an edge's or pcurve row's certificate is carried by every door that keeps its support". The probe saw `PcurveCertificate` numbers on dual bodies. So a map that copies them could hand the base gate a certificate no certifying scalar made. The text should instead say that **no certificate is copied**: an edge's, a pcurve row's, a locus's and a turn's are each earned at the base. How the base avoids re-deriving every row at every finish (carrying from the finished base operands, which the pair holds) is the unit's, and its cost is not in any probe figure.
- *Doors outside the gate that need a certifying lane* (a measure's quadrature, the shell and offset fits): they refuse at a dual today (`props.rs`, the dual policy's lanes are `None`). The state gives such a door a finished base operand it could run on. The text should be silent: whether they then run at the base and return a result with no derivative is its own question.
- *`Dual<Interval>` and the leaf switch:* at the box scalars a sweep door ends in a tier-2 leaf and the taker finishes (`AtRestPolicy::leaf`, `take`). So "each finish … every tier" is false there as I wrote it. The words that are true at every base: the copy is put through whatever the base scalar's own build runs at that door.
- *Inner finishes:* each copies out and gates, by construction: every finish in generic code goes through the scalar's policy (`finish.rs`, `pub fn finish` → `T::finish`; `props.rs`, `AtRestPolicy::finish`, "the one place a body's verdict is derived"). The text can say "each finish".

**4. Clause by clause.**
- **Rule:** the other's words, signed.
- **DL1:** the other's phrase, signed.
- **DL2:** the other's sentence, signed.
- **DL3 heading:** the other's, signed.
- **DL3 Proposal:** the other's paragraph, with four amendments, each for a reason above: no certificate is copied (in place of "an edge's certificate is the one stored record no map carries"); "what the base scalar's own build runs at that door" (the leaf switch); the failing-edge sentence; and three closing sentences (a number from outside the scalar; a request reads a dual evaluation; a body without derivatives). "The measured problem" stays.
- **DL5.3:** the other's two sentences, signed, plus the third.
- **DESIGN `[scalars]`, `[topology.tiers]`:** the other's sentences, signed.

**The whole text as I would sign it.**

*Rule* (PR body):
> A sensitivity request makes one build at a dual scalar whose numbers carry a value and a fixed count of derivatives, the request using the smallest compiled count at least n and ⌈n/K⌉ builds beyond the largest. Every decision reads the value. Each finish copies the body's values out as a body at the base scalar and gates that copy as any base-scalar body is gated; what it keeps is the certified copy with the dual body beside it, and the dual body is never itself finished. A request does not take a plain build the caller holds. Its cost is reported against today's and is not a condition.

*DUAL-DESIGN DL1, Proposal:* "consumed by exactly three uses: E4/E5 sensitivities (`Dual<f64>`)" → "consumed by exactly three uses: E4/E5 sensitivities (`Dual<f64>`, one tangent per seeded parameter up to a fixed count)".

*DL2:* "So the failure #687 names (a memo serving one parameter's pass from another's) is unrepresentable, and E4's n-pass sweep gets cross-pass reuse of the parameter-independent subgraph for free — thread pass k−1's `Evaluation<Dual64>` as `prior` (the door already exists: `evaluate(doc, prior, …)`, `eval/mod.rs:1002`)." →
> So the failure #687 names (a memo serving one seeding's build from another's) is unrepresentable: the key holds every tangent slot, so two builds share a node only where all their tangent bits agree.

*DL3, heading:* → "A Dual evaluation gates its base: each finish certifies a base-scalar copy, and the dual body is never finished".

*DL3*, from "**Proposal**: the E4 sensitivity pass evaluates WITHOUT the certified gates" through "swallowing typed errors." →
> **Proposal**: a dual evaluation runs the gates on its base, never on itself. Each finish at a dual copies the body's values out as a body at the base scalar (`T::Value`: `f64` at `Dual<f64>`) through the body's scalar map, and puts that body through what the base scalar's own build runs at that door. No certificate is copied: an edge's, a pcurve row's, a locus's and a turn's are each earned at the base. A refusal is the base gate's, and refuses the dual build; an edge that fails certification is refused there, at its node's finish, where a base-scalar build refuses it at the door that attached it. What the finish keeps is the certified base body with the dual body beside it, made only by that finish; the dual body is never itself finished, and nothing that reads a finished body reads a tangent. Certifying code stays closed to a dual by type (DL1, DL5.3): it only ever sees the base copy. A sensitivity request reads a dual evaluation, which states which parameter each tangent slot carries, and builds one where it is handed none; the evaluation's bases are a complete certified base-scalar evaluation of the document, and the report reads the measured value from a certified base and the tangent from the dual body beside it. Nothing is executed twice, so nothing is paired with another evaluation, refused per node or compared, and no build identity is checked. A number that enters from outside the scalar has no tangent: it reads as poison, never as zero, and a sensitivity through it forfeits (E9). A body without derivatives is the base-scalar build.

*geom-core README, DL5.3:*
- "the finding is the base evaluation's (DL3), and a dual pass does not make it again." → "the finding is made on the base copy each finish certifies (DL3), never on the dual."
- "a dual takes the one its base build took, on its value alone (DL1, DL3)" → "a dual takes it on its value alone (DL1)".
- "it holds no certificate, and its refusal is the base build's." → "it holds no certificate, and its refusal refuses the build."

*DESIGN `[scalars]`:* "so a dual's finished body is a replay's, tier 2 alone, with no verdict to read ([topology.tiers]);" → "so a dual is never finished: each finish at a dual certifies a copy of its base at the base scalar and keeps the dual body beside it (DUAL-DESIGN DL3);".

*DESIGN `[topology.tiers]`:* "At a scalar without certification rights the finished type is a replay's: tier 2 alone, carrying no verdict, and nothing that reads a verdict accepts it." →
> At a dual, which has no certification rights, nothing is finished: its finish certifies a copy of the body's base at the base scalar and keeps the dual body beside that certified copy (DUAL-DESIGN DL3).

**Where I looked, per factual sentence.**
- "Every decision reads the value": DESIGN `[scalars]`, "`Dual<Interval>` semantics" (value-part delegation); `dual.rs`, `KinkJacobian: Decide<Value = Self>`. Not re-read: `Decide for Dual`'s body.
- "Certifying code stays closed to a dual by type": `real.rs`, `CertifiedEnclosure: Real<Value = Self>`, `Certifies: Decide<Value = Self>`; `dual.rs`, `type Value = T`, `type Carries<C> = Uncertified`.
- "refused … at the door that attached it": `props.rs`, the two `attach_edge` bodies named in 2.
- "`T::Value`: `f64` at `Dual<f64>`": `dual.rs`, `type Value = T`.
- "the key holds every tangent slot" (DL2): not checked by me (`eval/memo.rs` unread this fork); it is DL2's own claim and the probe's.
- Built state, not today's tree: "the body's scalar map"; "the certified base body with the dual body beside it"; "states which parameter each tangent slot carries"; "No certificate is copied"; "a fixed count"; `sensitivities` without `of_record`.
- E9 on poison: cited from DL6's own text ("E9 already settled the tangent side: tangent poison forfeits its uses, never refuses"); ERROR-DESIGN E9 itself unread by me.

**5. What Ev is asked:** the one yes or no above. Nothing else is Ev's: slot counts, the derive, how the base avoids re-deriving rows, and the lane doors outside the gate are the unit's or their own rows.
