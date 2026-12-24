# Round 4: a bound inside a margin's arithmetic

The three round-3 reports, each with its addendum, are beside this file (`round-3-A.md`, `round-3-B.md`, `round-3-C.md`). Read the other two. As before: move on an argument, and weigh final states.

## Settled: say so only if you no longer hold one

- Everything settled in round 3's sheet.
- **E1, the final state:** over a parameter box check 4's arithmetic runs at the pair (PR 8421, clause 3), and the stored envelope is an `f64` read through the read door.
- **E3:** a report's ends are `Option<Ends>`; the stored `quadrature` stays `Option<Interval>`.
- **E4, the rule:** an upper bound can show a quantity within the band and never past it; a lower bound the other way round. Past what it can show, the answer is `k_stats::straddle`'s: undecided, splittable, on the escalation log, which `classify_replay` reads before it asks whether the record turned.
- **D4's sign:** `closed` less each end. If they agree, that is the sign; if they differ, a straddle.
- **E5:** the text restates the ratified row, PR 8421's clause 3 and `[tolerance.recourse]` (iv), and asks Ev nothing. The PR body names them.

## Open

**F1. Build the final form in this unit, or `Interval` through the read door as a named interim?** A and B: the final form. C: the interim, because `Held<f64>` rounds to nearest, so a stored "certified upper bound" could fall below the bound, and a final form has to say how a point scalar rounds outward. Two facts:
- `PcurveCertificate::envelope` is formed at the run's scalar today, so on the `f64` lane it is rounded to nearest today, on every lane.
- Its doc says what it is there: "It is the bound the lane's posture states, not a sup above every rounding: a conic's plane image ... reads its miss from the jets' values as computed (`[simple.conditioned]`), and that reading can sit below the true sup ... at rounding level."

C: does that answer the objection, or does the interim still win on something else? A and B: does the final form make anything on the `f64` lane worse than it is today?

**F2. Finality of a `Held` margin.** A and C: it records whether a bound went in. B: never final, unless a real caller has to mix; "the flag is cheap and exact, and I would take it then". Fact: `ReachBounds` is one type with `ReachBounds::exact(lever)` for a reading alone and a bound's form for the rest, taken by the same functions of `certify.rs`. B: is that the caller? If you hold otherwise, say how those functions keep an analytic arm out of `Held`.

**F3. Where the straddle is made.** A: `Margin::at_most(x)` and `at_least(x)`, whose own answer on the wrong side is the straddle. B: two doors likewise. C: no new doors with decisions of their own, but one helper beside `straddle` that takes a quantity's two ends, decides them and answers the sign or the straddle; an upper bound `x` on a distance is the pair `(0, x)`, a lower bound with nothing known above is `(x, f64::MAX)`. Both end in the same record. Which is the final state? Weigh: can a new site still decide a lone upper bound through `Margin::bound` and get a definite sign (does `Margin::bound` go away in yours)? What does a site write that holds *both* ends? What does each record on a passing row, where today's record is one verdict? What does limb 1's floor use, whose `Zero` means "no miss shown"?

## Your report

F1 to F3, each with whether it moved and on which argument, in at most 25 lines. Send it whole to `@parent`, headed `DESIGN ROUND 4: a bound inside a margin's arithmetic`. Run nothing. The same rules as before hold.
