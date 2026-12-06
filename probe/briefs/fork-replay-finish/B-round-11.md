## For Ev

**Yes. Your construction is a real state, with no recomputation, no check and no tape, and I ruled it out for a reason that was not yours.** I took "a dual inside the gate" to be excluded. What you excluded is a dual *counted as* certified. Your sketch never does that.

**1. What it is, in the kernel's terms.** One build runs, at a scalar whose numbers are a base value with derivatives carried beside it. Doors compute both in the same arithmetic. Every decision and every gate reads the base value only (the scalar already has a "value without its tangent" projection for this). The certificates and the verdict are about base values; the derivative is never an input to either. It is the "Z" of rounds 4 and 5 with the base certified in place instead of split off afterwards, and it is the same shape as the tape's recording scalar, carrying the derivative itself where the tape carries an identity.

**2. My four objections to Z, against your construction.**
- *The gate runs in every pass on the same bits.* Stands only if one derivative is carried per run. If a run carries all n, there is one run and one gate.
- *A base made by dual arithmetic and handed to a gate is a dual entering certification.* Withdrawn. That was my reading of your rule, and you have said what the rule is.
- *The sensitivity is of this run's body, not the displayed one.* Withdrawn: we both already held that a sensitivity request's own gated record is not your "over there".
- *Geometry made at a dual carries no certificates.* That is today's dual, which mints and never checks. A scalar that certifies its base would carry them. Whether the certificate types allow it is the one open mechanical question.

**3. Carrying the derivative, against the tape (both as if landed).**
- Both make true: one execution, nothing compared, decisions on the base only, a number from concrete-`f64` code has no derivative and says so.
- Carrying: no tape memory and no push. It is today's dual scalar made able to certify its base, and nesting (box enclosures, second derivatives) still comes free.
- What recommends the tape over it, two things:
  - **n parameters.** The kernel's scalar must be a small copyable number. Carried derivatives are then a fixed count K chosen at compile time, so n parameters cost ⌈n/K⌉ full gated builds, and the gate repeats. A tape identity is one small number whatever n is: one gated build, then n pushes.
  - **What the finished type says.** Under the tape the finished body holds no derivative at all; the derivatives sit in a table beside it. That is literally your `(d, certify(b))`. Carrying puts a derivative inside every number of the body that is called finished, so "the base is certified and the derivative is not" has to be said by the scalar's rules and not by the shape. You have just ruled that a dual is never finished; I would want the type to show it.

**4. What to decide, restated whole.** Three states, in my order of preference (lean, unsure between the first two):
1. **The tape**, if the largest single step's tape is at most 2 GB.
2. **Carrying the derivative**, if the tape does not fit, or if measurement shows ⌈n/K⌉ gated builds at K carried derivatives take no longer than one taped build plus n pushes, on the tour and the dual corpus at each document's own n. If you weigh simplicity and free nesting above the two points in 3, choose it outright; it is a sound state.
3. **The re-run with its check** now ranks last and stands only if neither of the others can be built.

## For the orchestrator
- This changes my round-10 rule: the fallback when the tape fails memory is carrying, not the re-run. The time test is now tape against carrying, not against today's dual runs (both beat today if either beats the other's bound; keep today's figure as a reference line).
- The open mechanical question for both 1 and 2 is the same and is already with the probe lane: can a scalar that certifies as `f64` and carries a payload hold certificates through `Real::Carries`, and are certificates typed at the scalar or at its value. If certificates hold scalar-typed numbers, carrying would put derivatives inside certificates; the tape would put identities there. Ask which fields.
- Ask the probe lane for the distribution of n (continuous parameters per document) in the tour and corpus: it fixes whether any practical K makes ⌈n/K⌉ = 1.
- DL1 says "A Dual never certifies — permanently" and that `CertifiedEnclosure` keeps no `Dual` impl. Either state 1 or 2 needs that clause reworded to what Ev said here (a derivative is never counted as certified; a base carried beside one may be). That is ratified text and Ev's own to change; provenance is PR 1146.
- I have not read how the gate's interior arithmetic is bounded today. If it is generic in the scalar and would run at the carrying scalar, derivatives would be computed through certification arithmetic for nothing; it should run on the value projection. Unchecked.
