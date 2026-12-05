## For Ev

**Your suspicion applies. I withdraw decision 1 (the definition). "Finished" does not belong on a dual body, and a dual should not pass a finish.** (likely)

**What a dual body is.** The sensitivity pass differentiates the build map (parameters to a measured number). That map factors through bodies, so its pushforward factors through tangent vectors to the space of bodies of one combinatorial structure, at the body the `f64` build made. A `Body<Dual>` is such a tangent vector stored with a second copy of its base point. It exists to carry tangents from one step to the next. One thing is read from it at the end: the tangent of the measured number (`stackup`, "the measure payload's tangent field").

**What a door takes from the "finished" type at a dual (checked in the code).** The geometry numbers, and the contact records carried through unread. No verdict (the census is empty at a dual). The tier-3 premises readers lean on (an edge lies on its carrier, a torus has R > r) are not facts the dual body brings: they are facts about the `f64` step being repeated. Every decision a dual door makes is a repeat of one the `f64` door made on the same bits.

**So what the present shape does** is exactly what you describe: `Replay` implements `FinishedBody`, and `finish` exists at a dual, so that doors written as "finished in, finished out" compile at a dual. Tier 2 at a dual is half a gate at a scalar that has no gate. By my own round-1 argument (same bits as the record, so re-checking adds nothing) it is as redundant as tier 3; it is there only for callers with no record.

**Provenance.** On PR 6308 you asked: "isn't the point of the certification type that it doesn't even type check to have a dual go there?" The answer built (PR 6326) was the tier-2 `Replay` as the dual's *finished* type; the sentence "a dual's finished body is a replay's" is agent-written, and you approved it in a list. "Never read as a shape" is agent-written on PR 5689, approved with "cool!". I did not find you asking for a dual to have a finished type anywhere. (likely)

**Two coherent final states with no finished standing at a dual.**

**N1. The dual body keeps its values, and is named for what it is.**
- `finish`, `FinishedBody` and the at-rest policy are bounded on scalars that certify; none exists at a dual. No tier runs there.
- A door's signature names "the scalar's operand": a finished body where the scalar certifies; at a dual a *transported body*, which claims nothing. The one sentence for a door at a dual: "the pushforward of this door's `f64` run; meaningful only where that run succeeded on the same values".
- Still held by contract and the CI gate, not by type: that the `f64` run happened. Values are still stored twice (record and dual), kept equal by determinism and one compared number.
- Earlier decisions: 2 (no witness) stands; 3 (the test door) stands and matters more, since no tier 2 catches a malformed test body; 4 (a dual pass skips a step whose base run failed) stands.

**N2 (I lean here, likely on direction, unsure on feasibility). No dual body is stored; a tangent is held with its base.**
- What passes between steps at a dual is a tangent field held together with the finished `f64` body it is tangent to (the record's own body, by reference, not a copy of its numbers).
- A door at a dual is a pushforward: it takes operand tangents and the record's result for the same step, lifts to dual numbers inside, runs the same generic construction, and lowers the result onto the record's result. Lowering compares each value with the record's, bit for bit, and keeps the tangent. Dual numbers exist only inside a step.
- Makes true: "finished" stands only where a gate ran. A tangent to a body no gate finished cannot be constructed, in tests either. Values are stored once. Drift is caught at every step, where today one number is compared at the end.
- Earlier decisions: 2 and 3 dissolve (the base *is* the operand; no separate witness, no test door). 4 holds by construction, and DL3's "nothing pairs the two evaluations node by node" reverses: they are paired at every step.
- History you should weigh. This was on the table on PR 5689. You wrote the dual object "probably should not carry the values itself", then that you were torn: values might be needed, and tangents stored apart from the base could be mis-paired. The designers withdrew it on those two grounds; you did not refuse it. Neither ground holds in this form (likely): a reader that needs value and tangent lifts them from the pair, and a tangent that holds its base cannot be paired with another.
- It does keep a per-step correspondence, which you questioned there ("why does it still need to find its anchor"). There it served the report's claim, which identity of inputs serves alone. Here it is what makes the dual body not exist. That is the trade.
- Unverified: that every stored quantity lifts and lowers (pcurve rows, contact records, the memo's keys), and `Dual<Interval>`, which would need an `Interval` base.

**Decisions.**
1. **A dual body is not finished and passes no finish: no `finish`, no `FinishedBody`, no tier at a dual.** Yes. Rejected: decision 1 as put to you.
2. **Which state.** N2 if the probe below passes; otherwise N1. Rejected: keeping today's shape with corrected words.
3. **Decisions 2 to 4 wait on that choice**, as listed under each state.
4. **Text, either way:** DESIGN `[scalars]` loses "a dual's finished body is a replay's"; DL3 says what passes between steps at a dual.

**The probe that decides 2.** For every step of every dual evaluation in the corpus: lift the record's operands with the pass's tangents, run the step, lower onto the record's result. It passes if every result has the record's keys and value bits, and if nothing a later step reads fails to lift. The measurement already in (6,175 comparisons, 0 structural differences) is the first half.

## For the orchestrator
- What round 1 protected: (a) doors run only on what the record finished; (b) no gate at a dual; (c) no bit-compared witness beside a dual body. (a) and (b) survive in both states. (c) survives in N1. In N2 my objection to a witness (a second thing beside an independent dual body) does not carry over, but its cost does: a comparison per step.
- Inside a step, N2 still runs generic code that finishes intermediates (a Boolean's parts). So N1's transported type is needed inside doors in N2 as well, crate-private. N1 is therefore the first unit of N2, not a competing end.
- Not traced: the commit that first implemented the at-rest policy for a dual, so "the doors' bound at a dual" is unsure beyond PRs 6326 and 5689.
- Fork 240's reason for tier 2 at a dual was that a scaffold dual body panics a door's closed-solid code. That only concerns callers with no record. Under N1 the test door must therefore land with, or before, tier 2's removal.
- If Ev reads N2 as the tangents-only proposal of PR 5689 returning: it is, with the base held by reference. Say so plainly.
