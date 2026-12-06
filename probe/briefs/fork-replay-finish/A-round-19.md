## For Ev
**The body changes: the facts call state 3 as the rule is worded, but the rule asked its first question the wrong way. Asked the way your sketch means it, the facts favour state 2. (likely)**
- **State 2** derivatives inside each number. **State 3** the re-run: a dual build compared against the `f64` record. **Certify** produce the at-rest checks' certificates. A number's **base** is the number with its derivatives removed.
- The rule asked: can a number carrying derivatives *itself* be a certifying scalar? No. The kernel's certifying types require "this number has no tangent" (`Value = Self`). A scalar given that bound anyway would let its derivatives into every certificate.
- Your sketch asked something else: whether the checks can certify the *base* while the derivative rides along, `certify(b)`. That needs the certifying types to hold base numbers (`T::Value`) rather than the scalar's own. Decisions already work this way at a dual (`Decide` delegates to the value). That is a change of the kernel's contract, which is yours to ratify, not something the type system forbids.
- Measured: n (the number of parameters a sensitivity request seeds) is 0–3 across the corpus and 3 on the tour, so the fixed count K can be 4. A dual build costs about what an `f64` build costs without its checks: 0.47× `f64` with them.
- **Decide today:** (1) Yes or no: certificates hold base numbers, so a number carrying derivatives can be gated on its base. Yes means state 2. No means state 3, today's arrangement plus the bit-for-bit check. (2) DL1's first sentence: "A derivative never certifies, and no decision, gate or certificate reads one — permanently." Its second becomes: "A base certifies wherever it is carried; a certificate holds base numbers only."

## For the orchestrator
**1. What the facts call.**
- *State 1 (table beside the body):* likely fails time. Its recording floor is measured at ≥ 2.86× `f64` with counters alone (Q6). Its budget, from the measured baseline, is (1 + 0.47n)× `f64`: 1.47× at n = 1, 2.41× at n = 3. Memory would pass without any listing: at n ≤ 3 a whole build's rows are ops × 3 × 8 B. The largest corpus document's n is not given; if it is ≥ 1, it is at most 2.5 GB, and the median document is 32 MB (computed). So listing (item 2) no longer decides state 1; time does.
- *State 2 as the signed text conditions it ("a payload scalar can certify"):* fails by type. Checked in the tree: `CertifiedEnclosure: Real<Value = Self>` (real.rs:2389), `Certifies: Decide<Value = Self>` (real.rs:2737), `Dual::Value = T` (dual.rs:473).
- *So, worded as signed, state 3.*

**2. The condition was asked wrongly.** It should have asked: can certification be typed at `T::Value`?
- Certificates `Certificate<T::Value>` and `Carries` holding base-typed records. Each certify half projects its numbers with `without_tangent` where it mints, so no body map is needed; the gate's decisions already read the value.
- The eight denials the probe lists become "certifies its value channel". DL5.3's "closed to a dual by type" becomes "closed to a derivative by type": certifying code reads only `T::Value`.
- Under that wording state 2 is viable. Time, assumed: one gated build at K = 4 costs the gate (≈ 0.55× `f64`, measured) plus a 4-slot build (≈ 1.3–2× the `f64` build without its gate, assumed from dual ≈ 1.05× at one slot). That is ≈ 1.1–1.45× `f64`, against a budget of 1.47–2.41×. Likely passes at every measured n.
- DL1's second sentence changes as in For Ev, so that it says where certificates' numbers live.
- I check the probe's reading on one point. A recording scalar whose payload is an identity (state 1) can take `Value = Self`, because an identity is not a tangent. So state 1 is not blocked by type; it is out on time.

**3. The time baseline.**
- It still means what I meant: no slower than a sensitivity request costs today.
- At the n the tree asks for (all of a document's toleranced axes, 0–3), it is small: ≤ 2.41× `f64`. That small budget is what rules out the tape's recording.
- Two amendments: sum only over documents with n ≥ 1, since the 95 runs with n = 0 make no request; and use the measured 0.47 rather than an assumed dual cost.

**4. Still needed, in order.**
- A measured 4-slot dual's build time. Only a prototype gives it; it decides state 2's time.
- Certificate fields (item 6): which hold scalar numbers, and so must take `T::Value`. This sizes the contract change, not whether it is possible.
- Items 2 (listing), 3 and 7 no longer decide anything. Item 3 bears on both state 2 and state 3 alike.
- K: if a future document has n > 4, it pays ⌈n/4⌉ gated builds. "All free variables", max 165, is not what stackup seeds (stackup.rs:688).
