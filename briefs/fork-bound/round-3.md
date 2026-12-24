# Round 3: a bound inside a margin's arithmetic

The three round-2 reports are beside this file (`round-2-A.md`, `round-2-B.md`, `round-2-C.md`). Read the other two in full. `docs/prompts/designer.md` still holds, and so does round 2's rule: **move on an argument, not to meet the others.**

## Settled: say so only if you no longer hold one

- The six points of round 2.
- **D2:** `Held<T>`, a type over `T::Value` whose only exit is a margin; `HeldBound` stays minted inside `predicate.rs`.
- **D3:** `Lever<f64>`: the pole is `Margin::levered_at`, the conditioning `Margin::sign_of(..).less(..)`.
- **D4, the store and the sign:** `closed: T` beside `quadrature: Option<Interval>`; the sign by `Margin::sign_of(closed).less(..)`, end by end. No midpoint enters `T`.

## Facts checked since (main at `ecde92b78` and later)

1. **Ev has ruled on where a lane computes over a box**, and none of the three round-1 reports named it. DESIGN `[scalars]`: `Interval` is "an enclosure of one real, or a box in a chart's own coordinates **over fixed geometry**"; `Sym<Interval>` is "a value over a parameter box, read through its expression". Its source, PR 8421 (merged 2026-12-06 on Ev's "the concept is good"), clause 3: "Over a parameter box a lane computes at the pair, with the chart cell's (u, v) as further variables beside the parameters, and cannot take a moving value as a plain interval (that conversion is not offered there, by its type)." It names as rejected: "sorting lanes into 'states an exact fact, so at the pair' and 'only bounds, so may keep converting'."
2. **What the tracker says of the time until then**, on `work/readreach/an-incidence-certificate-lifts-an-edges-residual-to-plain-interval-over-a-box.md` (parked, P2; `pcurve_cache` is one of its four sites): "the incidence certificate's residual is a quantity inside a lane that is zero at every member, and it is read at the pair, through the door. Until the lanes are generic its lift reads the door's bracket."
3. **Two measurements at `Sym<Interval>`** (round-2 A and C). With `d` read through the read door neither shows a verdict that check 4's arithmetic at `Interval` loses. With `d` read by the plain bracket it is as wide as the box. Where the chart's frame moves too, both forms refuse, because the hull itself is computed from plain brackets.
4. **A definite refusal over a leaf is not split.** `drive.rs`'s `classify_replay`: a node that failed after answering a decision otherwise than the witness did settles the leaf, which is refused `FlipCrossing` and is not bisected. Check 4's envelope is decided as a logged verdict (`envelope_verdict`). So by reading, A's `ResidualExceeded` at `w = 1e-2`, on a pair that certifies on smaller boxes, would end the leaf as a proven flip. Nobody has run it through the drive.
5. DESIGN `[tolerance.recourse]` (iv): "'Definite' means the reading certainly lies on the refused side ... An approximation that stops short of its target ... is definite only where that value certainly lies there."

## Open

**E1. Where the net and fitted lanes of check 4 compute.** A and B: at `Interval`, each `T` operand through the read door. C: at the run's scalar in `Held<T>`, on fact 1. Does fact 1 decide it, and if so, is `Interval` through the door (fact 2) the interim that this unit should build, or should it build the final form now? Say what each costs the parked row that will come after: what is thrown away, what stands.

**E2. Finality of a `Held` margin.** A and B: never final. C: `Held` records whether a bound went in, and a margin with none in it is final by the ordinary rule. Is there a caller that builds a `Held` and puts no bound in it, once E1 is answered? If not, which is simpler to state?

**E3. The volume's ends.** A and C: `f64`, for reports only. B: `Interval`, since a refused enclosure's two ends are ordinary numbers and the refusal lives in the decoration. What does a report hand its reader when the enclosure is refused, in each form? (`Bounds::ends` answers the ends *or a refusal*.)

**E4. A bound alone in a margin: which signs may it answer?** `Margin::bound(x)` decides `Positive` when `x` clears the band. For an *upper* bound on a residual that says only that nothing was shown. Under facts 4 and 5, should an upper bound past the band answer undecided and splittable, never a definite sign? If so, where does that live: in the margin's door (an upper bound and a lower bound are two doors, each able to answer one side), in `Held`, or at the envelope's verdict? List the callers of `Margin::bound` on the wrong side today, if any but the envelope.

**E5. The words, and Ev.** A and C say the text restates the ratified row and asks Ev nothing. B asked: "may a bound be combined with numbers read at the scalar before the decision, in a value that can only be decided on and never read back?" B: does A's and C's argument (the row decides that a bound never becomes a `T`; a means is not a limit on others, PR 9181) answer it? Everyone: the row's second column as you would merge it, in at most three sentences, true of what E1 and E4 build.

## Your report

Your position on E1 to E5, each with whether it moved and on which argument, in at most 50 lines. Run something only if an answer turns on it. Send it whole to `@parent` with `send_message`, headed `DESIGN ROUND 3: a bound inside a margin's arithmetic`. Push nothing, open no PR, read nothing under `analysis/`, and name no model.
