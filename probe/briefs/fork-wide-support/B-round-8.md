## For Ev

**Recommendation (likely): no new decision. Two clauses are added to text you approved, and one consequence of decision 1 is now scheduled.**
- **Brackets.** Any bracket taken of a value over a box is a read. A bracket here means the interval's two ends, a validity check, or a hand-off to a lane that computes in plain `Interval`. The value-with-expression pair answers such a request from its read door, so no looser view of a value remains.
- **Lanes that state an exact fact run at the pair.** An exact fact is one that holds at every member by construction: two surfaces touch, a cycle winds once, two carriers are one conic. These lanes run at the pair, with the chart cell's coordinates as further bracketed symbols. Lanes that only bound or prune keep computing in plain `Interval`. After the bracket change they receive each value's true range over the box, and what they still lose (that two coefficients move together) is the cost the driver's subdivision cures.

## For the orchestrator

**1. Which lanes run at the pair: C's state, which I adopt over my "every mixed lane".**

The line is round 1's shrink test applied to a lane's deciding quantity.
- If its true range over the box lies inside the band (an identity, an exact fact), no box narrower than the band certifies it once the coefficients are lifted. The lane must keep the expression.
- Otherwise, lifted true ranges leave a loss that shrinks with the box: cost.

Answers to the other two:
- To my own strongest sentence ("one design with the implicit-quantity frontier"): this still holds for the exact-fact lanes. `injective`'s Newton-shaped certificates over (p, u, v) are that frontier.
- To A's "(ii) held behind M29": for the bounding lanes, agreed. For the exact-fact lanes no measurement can make it cost, because E12's own argument decides it (an identity's enclosure is O(width) and never shrinks to the band). §4 binds: M29 orders the work, it does not choose the state.

C's "number back" lanes (L6, L7: a volume re-entered as a midpoint plus a pad) build their result at `T`, as their own unit. Agreed.

**2. Text: I sign C's two clauses, applied to main as merged.**
- E12, line 589–590: "…the choice of a selection's arm and the range a measure reports are each read…" → "…the choice of a selection's arm, the range a measure reports and any bracket taken of the value are each read…".
- DESIGN `[scalars]` line 449: after "boxes in a chart's own coordinates" insert "(of geometry that no parameter moves; a coefficient that moves with the document's parameters is a value over the parameter box)".
- No third clause for the exact-fact lanes. It follows from E12's Decision plus `[scalars]`' existing "the certificate is derived and carried at `T`".

**3. Does anything rely on a bracket containing a member's `f64` result?**

Read, briefly. No production caller I found compares a pair's bracket with an `f64` member result. The `encloses` helpers in `carrier_net.rs` and `props/quad` are test oracles against real truth. Ev's 2(a) already withdrew that promise for decisions. What does read it, and moves:
- (a) The test `volume_premises_door_bodies::walked_and_lifted_agree_bitwise…` (PR 8270) pins bit-parity between the pair's walk and plain `Interval`'s lift. It will part and must be re-cut.
- (b) E6's kernel rule "the witness and a zero-width replay of it record alike". At zero width the door's enclosure of a re-associated form contains the real but not necessarily the `f64` witness's rounding. Re-run that test with brackets taken from the door. If it parts, the fix is the 2(a) sentence applied to the zero-width record, not a retreat from the bracket change.
- (c) Not read: K telemetry's recorded margins (reporting only, I believe), and the dispositions in `bounds_census.rs`, which argue at a dual.

**Cost.** One bracket answered from the door, memoised per node per leaf. A pruning reader that wants many brackets pays the door's cheapest method. The value channel is that method's first rung, so a value whose interval is already tight costs nothing more. Measure distinct bracketed nodes per leaf, and the cache hit rate, in M29 or the unit. If the cost is prohibitive the answer is a cheaper enclosure behind the door, never a second, looser projection.

**4. Is this a decision of Ev's? No.** "Exact-fact lanes run at the pair" is decision 1 applied to tier 3, the same step E12 took one level up. Ev is told it, with the two clauses.
