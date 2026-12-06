## For Ev

**Yes.** Your construction is a third state, and I now recommend it over the tape (likely). I had ruled out "a dual inside the gate". What should be ruled out is narrower: a gate that reads a derivative. A gate that reads only the base of a (base, derivative) pair is fine.

**The state.** A sensitivity request builds its record once, at a scalar I'll call a *jet*: each number is `(b, d)`. `b` is the `f64` value. `d` holds its derivatives along all n parameters at once, not one pass per parameter.
- Every decision and every certificate is made on `b` exactly as at `f64`: the same escalation, and the same certificates held in the scalar's `Carries`.
- `d` is carried through the arithmetic and is never read by a gate, a decision or a certificate.
- The finished type is your `DualWithCertifiedBase`: the body's `b` numbers passed every tier, and its `d` numbers carry no claim. In types:
  - certification doors take the base (`b`, as `f64`);
  - a jet's `Carries` holds `f64`-base certificates;
  - nothing in the type lets `d` reach a certificate.
- One run, nothing recomputed, nothing compared, no tape. The derivative is made in the same run as the gated numbers, matched by construction because the pair is one number.

**What it makes true:**
- No second execution, no check and no tape.
- Box enclosures of derivatives and second derivatives come by nesting, as with today's dual: an `Interval` base gives E7/E5 bounds, and a jet over jets gives second order.

**What it costs:**
- n extra numbers per stored value. Memory is about (1+n)× the body; each operation does about n more multiply-adds.
- DL1's "a dual never certifies" is restated: what never certifies is a derivative; a base certifies wherever it is carried.
- *Leaves possible:* a number made by concrete-`f64` code (the offset fit) enters with no derivative. It must enter as poison (E9 forfeiture), never as zero, which is the same hole the tape has.

**Against the tape:** the same per-operation arithmetic, with no tape memory and no push step. What would favour the tape is wanting the derivatives chosen after the build, or reverse mode for very many parameters. Neither is a use today.

## For the orchestrator
1. **Which state:** a third. Not Z, which runs per parameter, splits the result into a body and then gates it. Not the tape, which carries an identity rather than a derivative. It is the tape's recording scalar with the payload being the n derivatives themselves.
2. **My objections to Z, against this state:**
   - *Gates run every pass on the same bits:* gone. All n parameters go in one run, gated once. It was against per-parameter passes.
   - *A dual entering certification:* gone by type. Gates read `b` only. It was against handing a dual-computed body to a gate after the fact. The DL1 restatement above is Ev's own construction, so it is Ev's to ratify.
   - *Equal to the user's body only by determinism:* the same as the request's own record in round 9. Not "over there".
   - *No certificates at a dual:* gone. The jet's `Carries` is `f64`'s, so certificates are made in the run. It was a property of today's dual policy, not of carrying a derivative.
3. **Is there a state with no tape, no second execution and no check?** Yes, this one. Nothing recommends the tape over it for any present use.
4. **Rule restated whole**, on the largest tour document and the dual corpus, each document at its own n. The jet wins if both hold:
   - (a) one jet build takes no longer than one plain `f64` record plus n dual runs;
   - (b) the largest body held during the build, jet numbers included, is at most 2 GB.
   If either fails: the tape under the round-10 rule. If that fails too: the dual body held with its record's body and checked where it is made (the other designer's round-10 form).
5. **Ask the probe lane:** whether escalation and `Carries` at `f64` read only the value channel, so that a payload-carrying scalar certifies identically. This is the one buildability question. Also count the numbers entering from outside the generic scalar (the profile's first pass, the offset fit), since each needs a poison derivative.
