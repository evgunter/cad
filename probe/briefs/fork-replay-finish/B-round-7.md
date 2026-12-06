## For Ev

**What in Y is by construction, and what the check is.**
- By construction: *which body a tangent belongs to*. The bundle holds the record's own finished body, is made in one place, and cannot be re-pointed. Nothing is compared to establish that.
- The check covers something else: whether the tangent is the derivative *of the computation that made that body*. To get a tangent, the dual step has to run the step's arithmetic again, because the derivative of `a·b` needs `a` and `b`, and the record keeps a step's result, not the intermediate numbers inside it. So the step's numbers exist from two executions: the record's, and the dual step's value halves. They are equal by the determinism rule (no fused operations; decisions read values only). The check is there to notice a kernel bug in that rule. It costs nothing extra: the value halves are in hand and must be read to be dropped.
- So "matched" is by construction. "Two executions of the same arithmetic gave the same bits" is a fact about floating-point code, and a type cannot state it.

**Is there a final state with nothing left to compare?** Only by having one execution, or by never re-executing. Three ways; I recommend none of them over Y. (likely)
1. **One execution does both.** The step runs once at dual numbers and the gates run on its value halves. This is the dual inside certification, which your own rule excludes, and is the value channel standing in for a body, which you objected to in this thread. Gating a base split off afterwards instead needs that base certified at `f64`, which is a second execution again.
2. **The record keeps a tape.** The `f64` build records every intermediate number of every step. The tangent pass reads them and recomputes nothing, so there is nothing to compare. Costs, as a final state: every evaluation stores every intermediate (or a sensitivity request first re-runs the whole build, gates included, with the tape on, and that run becomes the record); and the pass must still walk the tape in the same order as the build, which is its own alignment to hold. It turns a defect never observed (0 differences in 6,175 comparisons) into an impossibility, at the price of a second way of running every step.
3. **Y without the check.** The lower drops the value halves unread. Then it is by construction *given* the determinism rule, and a break in that rule yields a wrong tangent silently. You ruled that out on PR 5689.
- Why it is not a matter of effort: a tangent needs the intermediates. They are either recomputed (two executions: argue or compare), kept (a tape), or made in the same execution as the gated numbers (a dual in the gate). There is no fourth.

**Recommendation unchanged: Y with the check (likely).** No measurement would settle this; it is a choice. What would change it is your wanting the tape (2) for its own sake.

**The last sentence of DL3.** I sign the row-4 wording: a mismatch is a kernel defect observed in the lower's own branch, in every build, announced with its node and field, with no recourse. No input reaches it and no cause is known, so by your PR 7700 remark it is a panic, not a typed finding. I withdraw my typed-finding variant.

## For the orchestrator
- What the typed finding would have given its caller: the session survives and the other parameters' sensitivities are still reported. That is availability under a kernel bug, which the taxonomy does not buy. If the viewer needs to survive a panic in a sensitivity pass, that is a boundary question for the service, not for DL3.
- On (2): fork row 196 notes a designer on PR 5689 mentioning the kernel's recording scalar as a possible start of a tape. I have not looked at it; if Ev asks for (2), that is where a probe starts.
- With this, A and I hold one text in full.
