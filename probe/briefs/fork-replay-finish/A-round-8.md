## For Ev

**1. The two final states.**

**Y with its check.**
- *Makes true:* each tangent is bundled with the record's own body. Drift is caught at the step where it happens.
- *Twice:* every intermediate number of a step is computed by two executions, the record's and each pass's dual step. They are kept equal by the determinism rule and checked at the lower.
- *Doors:* the generic doors keep a `Dual` instantiation, so dual numbers still run through every door inside a step. The dual's at-rest policy stays, the record binding stays, and the CI gate that keeps duals on the recorded path stays.
- *Cost with no sensitivity asked:* nothing.

**The tape.**
- A sensitivity request runs the build once at a recording scalar: `f64` values, with every operation's local partials recorded. The gates run on that build, so it is the record. Each step's tape is pushed through by all n parameters' tangents and then dropped, so memory is one step's tape, not the whole build's.
- *Makes true:* nothing is computed twice, so a drift between two executions cannot exist. The branches are the record's own. The output per step is exactly Y's bundle, the record's body plus a tangent.
- *The dual leaves the kernel's doors entirely:* no `Dual` instantiation of any door, no dual at-rest policy, no record binding, no CI gate for it.
- *Twice / kept in step by hand:* nothing. The partial rules per operation replace the dual's tangent rules one for one.
- *Leaves possible:* a tape too large for one step.
- *`Dual<Interval>`* (the derivative enclosures E7 uses to prune) becomes an interval-valued tape. *Second derivatives* need second-order partials on the tape, where today they would be dual-of-dual (unsure whether anything needs them).
- *Cost with no sensitivity asked:* nothing. The plain `f64` build does not record. The display build and the taped record share inputs exactly as any rebuild does.

**2. A measurement, with a threshold I hold myself to now.** Measure, on the tour and the dual corpus:
- the largest single step's tape, in bytes;
- the time of one taped build plus n tangent pushes, against today's n dual runs.

The tape is the better final state if both hold: the largest step's tape is ≤ 10× that step's output body, and the total time is ≤ the n dual runs. If either fails, Y.

**3. Y is a step toward the tape, not a detour.** Y's bundle (the record's body plus a tangent), its one producer per step and "a pass runs no node the record did not finish" all survive unchanged. Only the inside of a step changes: lift, re-run and lower become a push through the tape, and the check vanishes with the second execution.

**4. Recommendation (unsure between the two, likely on the order).** Build Y's bundle now, and decide the inside of a step by the number in point 2. On final-state grounds alone I lean to the tape: it makes drift unrepresentable and removes the dual from every door.

## For the orchestrator
- B's claim that the tape has "its own alignment to hold" does not apply when each step's tape is pushed and dropped within that step. The tape is the step's own operation sequence, and nothing walks it against another sequence. B's "a second way of running every step" is the recording scalar. In return the `Dual` instantiation of every door goes, so the count of ways stays the same.
- I do not expect one answer with B unless B weighs the dual leaving the doors. If B does not, put both to Ev as a choice, with my threshold stated.
- Not checked: whether anything in production uses second derivatives (dual-of-dual), or `Dual<Interval>` (M27 Q4 asks the latter).
