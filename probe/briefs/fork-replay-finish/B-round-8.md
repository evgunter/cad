## For Ev

**I move: the tape may be the better final state, and numbers can rule it out. I was wrong to call it "a second way of running every step".** A tape pass runs no step. It applies a linear map the build wrote down. Terms: the *record* is the gated `f64` build; a *tape* is the list of arithmetic operations a step actually executed, each with its local derivatives.

**1. The two final states.**

**Y with its check.**
- True: a tangent is bundled with the record's own body. Possible: a determinism break between the `f64` step and its dual re-run, caught by a panic.
- Twice: each step's arithmetic is executed twice. Every generic door exists at a dual as well as at `f64`, and the rules that keep a dual out of certification stay.
- An evaluation with no sensitivity asked pays nothing.
- Derivative enclosures over a box (`Dual<Interval>`) and second derivatives come free, by nesting scalars.

**The tape.**
- True: the tangent is a linear function of the one computation that made the body. Nothing is executed twice, and nothing is compared. The branch taken is the record's, because the tape is what ran.
- The dual scalar leaves the kernel's doors: no door is instantiated at a dual, and the keep-out rules have nothing to keep out. The gated build runs at a recording scalar: `f64` arithmetic plus a log. The kernel already has a scalar of that kind that certifies (`Probe`, which logs decisions).
- Possible that should not be: a stored number computed outside the recording scalar gets no tangent. The same hole exists at a dual today, as a typed "cannot lift".
- What an evaluation pays: nothing, if recording is on only for the record a sensitivity request builds. The sensitivity driver already builds its own `f64` record today. The tangents are then of that record's bodies, which equal the displayed ones as two runs of the same `f64` code.
- Enclosures over a box need an interval tape; second derivatives need a tape of the tape pass. Neither comes free.

**2. Measurement or choice: a number can rule the tape out; it cannot choose it alone.**
- The thresholds I hold myself to before seeing anything, on the largest tour document: the recorded build takes at most twice the plain `f64` build, and the tape fits in 2 GB. Past either: Y.
- Within both, the choice left to you is one sentence each: *Y keeps the dual scalar in every door and gets box enclosures and second derivatives by nesting; the tape removes the dual from the doors and the check with it, and each further kind of derivative is its own tape.*

**3. Y is mostly a detour if the tape is chosen.** What survives: the bundle (the record's body with its tangent), the pass as a walk over the record's nodes, and "nothing at a dual is finished". What does not: the lift, the lower, the check and its panic sentence, and renaming the doors' operand at a dual, since no door would run at a dual. So do not build Y's lift and lower before this is settled.

**4. Recommendation: the tape if both numbers are under threshold and you do not need box enclosures soon; otherwise Y.** Likely on the rule, unsure which side it lands. I expect to hold one answer with the other designer.

## For the orchestrator
- Ask the probe lane, beside operation counts: bytes per recorded operation; whether `Probe` runs the whole gated build including escalation today (I read only that the policy lists it as certifying); and how many stored numbers of an `f64` body come from concrete-`f64` code that no generic scalar passes through (the offset fit is one: "an `f64` module throughout").
- E7's monotonicity pruning and E5's contribution bounds are `Dual<Interval>`'s stated uses (DL1). No production code evaluates at it today (the CI gate's homes name `Dual64` only). Whether they are near-term decides the "box enclosures soon" clause; that is a roadmap fact I have not checked.
- The sentence "equal as two runs of the same `f64` code" assumes the recording scalar's arithmetic is `f64`'s bit for bit. If the pass must extend the *displayed* evaluation instead (my round-5 point 2), recording is always on and the time threshold applies to every evaluation; then I would tighten it to 10%.
- The fallback already in the tree (the record-bound door and the CI gate) holds meanwhile; nothing needs to land before the numbers.
