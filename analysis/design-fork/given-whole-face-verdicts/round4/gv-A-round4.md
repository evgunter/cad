## For Ev

**Decision (likely).** One rule for every act that leaves several surface records on one: the n-ary fold, a pair Boolean's own glue, the merge's run and the half revolve. Each face that would move, together with the faces that move with it, is read against a candidate record, over that face. The kept record is the first candidate, in the act's order, that every such face reads Zero against. If none holds, the act refuses. For an n-ary operator this is decided at its door before the fold; a fold step carries the decision and reads no carrier.

**The pair Boolean is in this question, not a second one.** The n-ary pass's verdicts are the pair door's readings, so one claim would otherwise be metered two ways in one operation, and the apart case below turns on it. The pair door's extent (the ball of both decided faces and every moved face) is agent text (commit `f8fbcfe3f9`). Your own words on PR 5737, "meter an angle in whatever way is required to make all geometry correct to within epsilon", ask for the faces that move. They do not ask for the face that stays.

**Worked body (run on today's code by another report).** Two slab tops meet: a short one tilted 0.5ε per unit, and a level one L long. Today the result depends on L, and not monotonically:
- L = 1: one top face;
- L = 15: refused;
- L = 100: two top faces.

Under the rule there is one top face at every L, on the level record. Two more bodies come out order-free and building on the plate's or level slab's record: three slabs in any order, and a plate with blocks at ±0.9ε.

**Run / not run.** I ran nothing; I read the code. Another report ran today's code. Not run: the rule itself (unbuilt), curved carriers, a given tangency, a subtract, the half revolve.

**Texts.**
- **T4 and T5: I sign the words.** Put T5 before the turn sentence, after "…the least over all points is not owed.". Where it stands now, "A direction drawn between them" loses its "them".
- **T1: I sign, with no apart clause** (below). Its kept-rule sentence reads: "…the first of the set's records that every face moving onto it, with the faces that move with it, reads Zero against, over that face."
- **T2:** "the door then decides the one record of each set those verdicts chain (below), and the fold decides no carrier pair"; and "a glue keeps the first description, in the kept rule's order, that holds every face of its set (a subtract's `from` is listed first)".
- **T3** (`[topo.one-record.kept]`), replacing its first three sentences; the sentence on copies stays:
  > The kept record is the first record, in the act's order, that every face the act would move onto it reads Zero against, over that face. The act's order is the one record that alone is also worn by a face outside the faces the act leaves on one record, then the rest as written: the members' list order for an n-ary operator, the first-written side's first for the Boolean, the faces' order for a merge's run, the first cap for a half revolve. An undecided reading passes a record over, and where none holds the act refuses. One rule computes it for every act (`one_record::kept_of`): values only rule a record out; between two that hold, keys and written order choose.
- **`[topo.one-record.boolean]`, following from T3 and T4:** "It then reads each such pair again over the two decided faces and every moved face (`carrier_pair::glue_extent`)" becomes "It then reads each face that moves against the kept record, over that face (`[topo.one-record.kept]`)". The bullet's last sentence loses ", so two verdicts never compose into one neither decided".

**Moved since last round.**
- **A set holding a pair the pass read apart now builds.**
  - *The test I checked:* `Relation` has no apart variant, and `glue::decided_glue` sends an apart pair to `distinct`, which records no glue and no row. So the union's rows never say "apart". The refusal argument from "rows cannot say both" has nothing to stand on.
  - *Body:* two strips rolled 0.9ε per unit about their own axes, meeting on a level plate. On the plate's record every face lies within 0.9ε, so the geometry is right and a refusal protects nothing.
  - *Condition:* this holds only with the pair door bound as above. If the pair door keeps the ball of both faces, I go back to refusing.
- **T5's place:** moved, by the "them" test above.

**Still holding.** The candidate order keeps the existing record-worn-outside preference first, and the set gains only the faces that `moved_closure` moves (same-record adjacency). It does not gain every face a member wears on that record.
- *Test:* a block with two far-apart feet on one record, one foot on a plate, the free foot standing more than ε off the plate's plane.
  - *Adjacency closure:* the free foot stays on its own record. That is correct, since putting it on the plate's record would compose two verdicts.
  - *"Every face wearing the record":* reads the free foot against the plate. If the plate cannot go onto the block's record either, it refuses a body that has a right answer.

**PR 7140 (all unmeasured).**
- *Refuse today, would build:*
  - the ±0.9ε plate;
  - the three-box chain;
  - three bricks 0.6ε apart;
  - the slab pair at L = 15;
  - a small tilted block on a long plate;
  - sets holding an apart pair.
- *Change shape:* the L = 100 slab pair goes from two top faces to one.
- *Build today, could refuse:*
  - a set face whose discarded part stands more than ε off the kept record, since the door reads whole member faces;
  - a face within a hair of ε, where the reading's bound is looser than the write gate's.

**Confidence.**
- The rule, read at the door: likely.
- Binding the pair door: likely.
- Building the apart case: likely, conditional on binding the pair door.
- The T3 order and adjacency closure: likely.
- T5's place: sure.

## For the orchestrator

- **P1: settled to build, conditional on P2.**
  - The claim checks out in the tree. `decided_glue` routes `CarrierVerdict::Apart` to `distinct(...)`, which yields a glue only for a tangency or junction. `Relation` has no apart variant, and `GlueVerdict::of_rows` keeps glued classes only. So the union's rows hold nothing for an apart pair.
  - Every chained pair whose boxes don't meet is equally rowless today, so the rows test does not separate the two sides.
  - Refusal stays the fallback if P2 goes the other way.
- **P2: bound, and in scope.**
  - *Provenance:* the ball extent is `f8fbcfe3f9` ("Ruling 3", agent). DESIGN `[tolerance.epsilon]`'s bold sentence is Ev's own words (commit `3e1da7e374`). Its gloss, "the distance of each face's own points from the other's carrier for parallelism", was written by an agent in that same commit and is symmetric. It is a fair reading for parallelism as a classification. For a glue, "the geometry it governs" is what moves, so I would not reword DESIGN. Flag it to Ev as the one sentence a reader might cite against the star rule.
  - *Not separable:* P1 depends on it, and the pass is the pair door.
- **P3: one answer, not three.**
  - Read-and-rule-out with keys choosing among admissible records is one answer. The worn-outside preference is a harmless tie-break among admissible records, not a necessity: dropping it leaves a correct two-record result. I sign it for fewer records.
  - "Every face wearing the record" and "the record moves whole" are a second answer. It over-refuses on the far-feet body, or composes if left unread.
  - `moved_closure` follows same-record adjacency only, so the claim that it "moves both" holds only where the two faces are adjacent.
- **P4:** as in the For Ev section. T1 is signed without the apart bracket, with the closure worded as adjacency. It replaces the paragraph's first two sentences and keeps the third (the step rows sentence).
- **Unchecked:** the step's own output merge (`merge_coplanar_faces_unjoined`) deciding pairs on distinct records; the half revolve's closure (`one_record_across`); how a later member's set record reaches the first step.
