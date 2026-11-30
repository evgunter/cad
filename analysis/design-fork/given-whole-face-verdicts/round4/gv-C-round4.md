## For Ev

**Decision (likely).** Every act that leaves several surface records on one follows one rule: the n-ary union's sets, the merge's run, the pair boolean's own glue, and the half revolve.
- Each face that would move is read against a candidate record, over that face.
- The kept record is the first candidate that every such face reads Zero against. If none qualifies, the act refuses, and the refusal is the same in every member order.
- Candidates are taken in this order: first the one record that is also worn by a face the act leaves alone, then the rest as written (list order).
- The n-ary union decides each set before the fold. A fold step carries that decision and reads no carrier.

**Worked body.**
- A plate at 0 with blocks at +0.9ε and −0.9ε refuses in all six orders today. Under the rule it keeps the plate's record in every order, and every face moves at most 0.9ε.
- Three slabs with flush tops (C tilted, A level, B 100 long) are order-dependent today: one order panics and one ends in a kernel-defect refusal. Under the rule all four orders build on A's record.

**What was run.**
- *Run by another report, on today's code:* the plate, the slabs, a three-box chain, a merge of three walls (it builds with a corner 0.90ε off a record no one read against it), and a pair of slabs. In the pair, a short slab tilted 0.5ε per unit sits beside a level one L long. It gives one top face at L = 1, refuses at L = 15, and gives two top faces at L = 100.
- *Not built or run:* the rule itself, curved carriers, a given tangency, the half revolve, subtract and intersect. I ran nothing.

**Texts.** I sign T4 and T5's words. T5 goes before the turn sentence, after "…the least over all points is not owed.": where it stands now, "A direction drawn between *them*" loses its antecedent.
- **T1** as the candidate, with two changes:
  - the chain clause reads "chain member faces, each with the faces the act moves with it (`[topo.one-record.token]`'s closure), into sets";
  - "or one holding a pair the pass decided apart" comes out.
- **T2**, the two clauses:
  - "…judged once, pairwise, before the fold (below), and the door then decides the one record of each set those verdicts chain (below); the fold decides no carrier pair; and a name…"
  - "a glue keeps the description of the first record, in the kept rule's order, that holds every face of its set (a subtract's `from` is listed first)".
- **T3**, the clause whole:
  > **`[topo.one-record.kept]` The kept record** is the first record, in the act's order, that every face the act would move onto it reads Zero against, over that face. The act's order puts first the one record that alone is also worn by a face outside the faces the act leaves on one record (for the Boolean, the faces of its glued pairs; for an n-ary operator, its sets; for a merge, the run; for a half revolve, the two caps), then the rest as written: the members' list order, the Boolean's first-written side first, a run's faces in the order the merge meets them. An undecided reading passes a record over; where none holds, the act refuses, the same in every order. One rule computes it for every act (`one_record::kept_of`): values only rule a record out, and between two that hold, keys choose. The copies of a cell the Boolean's result holds where two operands' copies meet — the lump's region, a seam's edges, a shared point — are the first-written side's (`boolean::glue::FIRST_WRITTEN`), and a kept face of the other side's record is moved onto it by the act.
- **The Boolean bullet**, to match:
  - "reads each such pair again over the two decided faces and every moved face" becomes "picks each pair's kept record by `[topo.one-record.kept]`";
  - its last sentence ends at "keeps the record it was left on".

**Points settled.**
1. **A set holding a pair the pass decided apart: build it** (likely). I drop my earlier refusal. My test was that the union's rows cannot say both "apart" and "one record", but no row says "apart":
   - `crate::Relation` has no apart variant;
   - `glue::decided_glue` sends an apart reading to `distinct`, which yields at most a tangency or a junction.
   
   Body: two strips meeting at a corner, each rolled 0.9ε per unit, on a level plate. On the plate's record every face lies within 0.9ε, so the refusal protects nothing. An apart pair that overlaps in area is already refused by its own pair judgement (in-band crossing), so the case never reaches the set.
2. **The pair boolean's glue is bound, and it is in scope.**
   - *First test, the order rule:* DM4 makes a two-member union its one judgement. Keep the key census and narrow only the extent, and `Union([X,Y])` at L = 15 refuses in one order and builds in the other. DESIGN calls that a kernel defect.
   - *Second test, whose words:* the ball of both faces (`glue_extent`) is agent text in `[topo.one-record.boolean]` (2026-11-10/11). Your ruling in `[tolerance.epsilon]` is "an angle is metered in whatever way is required to make all geometry correct to within ε", and the same paragraph meters parallelism by "the distance of each face's own points from the other's carrier". The star reading is that.
   - *Changes shape:* B's pair at L = 100 becomes one top face; L = 15 builds.
3. **The candidate order: keep the existing preference, then list order. Records do not move whole.**
   - *Body:* a block whose two separate feet share one record, one foot on a plate, the free foot standing off the plate's record by more than ε.
   - *With the preference:* it keeps the block's record if the plate reads Zero against it. Otherwise it keeps the plate's record and moves only the touching foot, which `[topo.one-record]` allows ("a face the token does not move keeps its record"). It builds either way.
   - *If the record moves whole:* the free foot fails against the plate's record, and on a large plate the block's record fails too, so it refuses. That refusal protects nothing.
   - *List order alone:* builds and refuses the same bodies, but splits the block's record where the preference would keep it.
   - My earlier T1 clause rested on `moved_closure` moving both feet. It does not: it follows only edges across which the faces wear one record. So the set takes in the closure, not every face wearing the record.

**PR 7140 (all unmeasured).**
- *Would newly refuse:* a member face whose discarded part stands more than ε off the kept record while its kept part does not; merges built today with a far face more than ε off a record never read.
- *Would newly build:* the ± plate, the three-box chain, a staircase of three bricks 0.6ε apart, the walls at 0.7ε per unit, and the pair at L = 15.
- *Would change shape:* the pair at L = 100, from two top faces to one.

**Confidence.**
- The rule, and that it is read at the door: likely.
- Points 1, 2 and 3: likely.
- T5's place: sure.

## For the orchestrator

- **P1.** Settled for building. My row test is refuted (`Relation` has no apart variant; `decided_glue`). Building does not depend on P2: an apart pair inside a set either does not overlap, so nothing contradicts, or overlaps, and then its pair judgement refuses as an in-band crossing (likely, not run).
- **P2.** Bound, and in scope. A two-member union is the pair door, and T4, which all three sign, already changes its extent. The extent change implements `[tolerance.epsilon]`. The ruled sentence is Ev's (row 199, PR 5737); the parallelism lever sentence beside it reaches `-S` only at a merge commit (PR 6256), so I have not traced its author. The ball is agent text (`215165e60d`, `f8fbcfe3f9`). The census's "Ruling 3" there is a review ruling, not Ev's.
- **P3.** Settled with the preference-first report. Of the three proposals, the closure clause (corrected to `moved_closure`) and the preference are one compatible answer. "The record moves whole" is rejected: on the far-feet body it refuses where the preference builds correctly.
- **P4 notes.**
  - T1 keeps the paragraph's third sentence; my wording is above.
  - T4's phrase stands in `[topo.one-record.boolean]`'s last sentence ("A face an earlier token moved keeps the record it was left on, so two verdicts never compose…").
  - Under P2, the Boolean bullet's "Where that reading is in band or Distinct the pair is not glued" becomes "where no record holds", and the census-and-reread loop stays.
- **Not checked:** the half revolve's closure; how a later-listed member's record reaches the first step that needs it (the in-member-space move proposed earlier is still plausible and unchecked).
