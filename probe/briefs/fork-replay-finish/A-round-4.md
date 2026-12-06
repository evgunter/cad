## For Ev

**Your sentence describes Y. I move to Y (likely), and I expect we can sign one text.**

The *record* is the `f64` build, where the gates ran. A *step* is one door of the build, for example a Boolean.

**X: a dual body.** Every number holds its value and its tangent together.
- **The bundle:** value and tangent, per number. That pairing is matched by construction.
- **Its base:** a second computation of the record's numbers, not the record's body itself.
- **Made by:** any door run at a dual, test code included. One evaluator door and a CI gate keep production on the record's path.
- **Matched to the record:** by determinism only, across the whole chain. The only check is the measured number at the end; a drift elsewhere fails there or not at all.
- **Pointer that could drift:** none. The original body is over there, and the link to it is by inputs and determinism, not by a typed bundle.

**Y: a tangent bundled with the record's own finished body.**
- **The bundle:** the record's finished body for that step, plus the tangent.
- **Its base:** the body the gates finished, itself, not a copy.
- **Made by:** one place only, the end of a step in the record-bound dual run. Tests can make one only from a body the gate finished.
- **Inside a step:** the step lifts its operands. The record's own bodies and their tangents become dual numbers, the same generic door runs, and the result is lowered onto the record's result for that step. Lowering checks every value bit for bit against the record's and keeps only the tangent.
- **Matched by construction:** the step's inputs, which are the record's bodies, and the bundle's base, which is immovable once made.
- **Matched by a check:** the step's recomputed output against the record's output, at the lower. A mismatch refuses typed at that step.
- **Pointer that could drift:** the base is a reference, but it is set once, where the tangent was computed from it, and cannot be re-pointed.

**Why this moves me.** I had read "why does it still need to find its anchor" as rejecting any per-step tie to the record. Your restatement says the concern is a tie that could drift, and that a single bundle matched where it is made is wanted. Y is that; X is not. X's strength was having no tie, but its base is a copy that is right only if every earlier step stayed deterministic.

**What Y makes true:**
- A tangent at a body no gate finished cannot be constructed, in tests too.
- Values exist once.
- Drift is caught at the step where it happens.

**What Y costs:**
- A lift, a lower and a full-body comparison at each step of each pass.
- Inside a step, dual numbers still exist for the door's own intermediates, for example a Boolean's pieces.
- `Dual<Interval>` would need an `Interval` record. No production code uses it today.

**Recommendation (likely):**
- **Y.** The witness question and the test door dissolve.
- DL3's "nothing pairs the two evaluations node by node" becomes "each step's result is the record's body for that step, with its tangent".

**What would change it:** the lift-and-lower probe failing. That is, something a later step reads (pcurve rows, contact records) cannot be rebuilt from the record's body plus tangents, or a step's lowered keys do not line up with the record's. Then X, with its three guards.

## For the orchestrator
- Run the probe in the other reply as written, over the corpus. Its first question is whether the body type can store a tangent-only number. I have not checked that either.
- Converged with the other designer on Y. One DL3 text should be signable next round.
