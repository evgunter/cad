## For Ev

**Recommendation (likely): every certified lane that mixes chart cells with parameter-moved geometry runs at the pair (`Sym<Interval>`), with the cell's (u, v) as further bracketed symbols. No lane is sorted into "may keep lifting".** Two clauses and one corrected sentence go to you as "found and scheduled"; none is a new decision.

**1. Final state, weighed as landed.** I withdraw "held behind the measurement": that was ordering, not a final state. I sign the other reply that puts every mixed lane at the pair (B).
- **Answering the strongest sentence of the reply that splits the lanes:** "bounding lanes lift true ranges after the bracket change; what they still lose is cost".
  - True per read, but the line between cost and defect falls per *quantity*, not per *lane*. `ssi::certify`, which that reply sorts as bounding, certifies a section curve on both surfaces: a residual that is zero at every member, which a lift makes O(width). That is the exact-fact case inside a "bounding" lane.
  - A two-kind sort of lanes kept by hand is the per-site discipline your decision retired.
  - At the pair, a bounding read costs only what the lazy door costs.
- **Answering B's strongest:** "these lanes certify identities … the defect E12 opened on". Agreed. And as B says, Newton over (p, u, v) is E12's frontier for implicit quantities, so the lanes at the pair and that frontier are one design.
- **M29 orders the work:** exact-fact quantities first, bounding lanes by leaf time. It does not choose the state.

**2. Text on main, sentence by sentence.**
- **E12 Decision, list of reads:** C's clause. "…and the range a measure reports are each read…" → "…the range a measure reports and any bracket taken of the value are each read…".
- **DESIGN `[scalars]`, Interval roles:** B's wording, because it states the final state and not only the premise. "…and boxes in a chart's own coordinates;" → "…and boxes in a chart's own coordinates over geometry fixed at a point of the parameters; over a parameter box a chart cell's coordinates are read beside the parameters, through the same door;". I drop my own clause.
- **New (found this round):** E12's bullet on the structural question says "A `Sym<T>` run's value channel is the plain `T` run's except where a construction chose a closed spelling on this answer." Once a bracket (and so a lift) answers from the door, a lane's result re-entered at `T` differs from the plain run. PR 7724's meet at `Sym` already makes it false. → "…except where a construction chose a closed spelling on this answer, or where a value was read through the door (its bracket among them)."

**3. Does anything rely on the bracket containing a member's `f64` result, not the real value?**
- I found no `src` claim of that (a grep of `src` for member-containment wording; not an exhaustive read).
- The one ratified reliance is the sentence above, and it is about equality to the plain run, not about members. Its only consumers are the tier-off byte differential, which goes with the off mode, and the determinism rows, which compare `Sym` runs with each other and are unaffected.
- If a caller of member containment does turn up, it is a 2(a) site: it promises the real value, so that caller is re-posed, not the bracket.
- **Cost** is unmeasured. If pruning readers (bvh, cover) ask for so many brackets that the door dominates, the final state is unchanged: the door answers from its per-node cache, and a pruning caller may take the cached interval half, since a prune that fails only costs a split.

**4. Is "lanes at the pair" a decision of its own?** No. DESIGN `[scalars]` already says a lane's certificate "is derived and carried at `T`". At a box, `T` is the pair; these lanes are where that was not done.

## For the orchestrator

- **Rows:**
  - One unit, "the pair's bracket is the read door": census rows 3, 5 and 6, and the lift half of row 4.
  - One design row: tier-3 lanes at the pair over (p, u, v), merged with `param-box-certification-of-implicit-quantities` and ordered by M29's exact-fact and bounding split (C's sort is the right ordering).
  - L6 and L7, the "number back" re-entries: their own unit, building the result at `T`.
- **The E12 structural-question sentence** is the third text edit. It is shown to Ev as a consequence of 7852 plus 7724, not as a question.
- **The pruning-caller exception above** ("may take the cached half") is mine. Check with the others before it goes in any text. I would keep it out of ratified text: it is an engineering choice under the shrink test.
