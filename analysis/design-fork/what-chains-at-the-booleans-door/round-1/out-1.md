## For Ev

**Recommendation (likely): stop refusing a chain that no record holds. Split it instead, using the rule you approved. The output merge then reads only keys.**

- **Set at the door.** Pairs that some record holds still chain together, exactly as now. Where a record holds the whole chain, the rule you approved picks the kept record, and nothing changes. Where no record holds the whole chain, the chain splits. Each candidate record *holds a part*: its own faces in the chain, plus every chain face joined to them through faces it holds. The first record in written order whose part is not inside another record's part keeps that part. The rest of the chain is split again the same way. The door then reads a pair the split leaves between two parts exactly as a pair no record holds: if every reading that rules out joining the two parts is definite, the pair goes to the distinct-carrier lane; if one is undecided, it is left to the stage that meets it, which refuses there.
- **Output merge.** It reads no values. A run is neighbouring faces on one record. Neighbours on two records are two surfaces (DESIGN: "Two distinct records at rest are two surfaces"). Whether they should have been one face is judged by the finish gate's maximal-faces reading, and only there (`MergeableFacesAtRest`, `MergeUndecidedAtRest`). `OutputRunOnRecords` goes.

Terms used here:
- *Record*: a surface description that faces wear.
- *Held*: every face that would move onto a record, read over its own extent (with the faces that move with it), reads Zero against that record.
- *Chain*: the faces that held pairs link together.
- *Written order*: operand A's records first, each in face order, then B's.

**The premise, corrected (likely).** The walled body does not show that edge-only pairs (two faces meeting only along an edge) are wrong at the door. Without them, 74 neighbour runs and 34 flush corners fail in the uncommitted experiment, so the door needs them. What it shows is that "held" is not transitive:
- B2 is held with A1 on A1's record. B2 is also held with A11 on A11's record.
- "Chain, then refuse a set no record holds" turns two different records' holdings into a demand that no record can meet.
- That refusal also contradicts the door's own rule for a single pair: an undecided pair refuses only where some stage meets it. A∪B is A itself. In it, A1 and A11 never meet, yet the operation refuses because of how they relate to each other.

**Ratified text this changes.**
- In `[topo.one-record.kept]` you approved, on PR 7926, "where no record holds the act refuses". That text was agent-written. None of PR 7926's bodies had a chain that no record holds, so the case was never put to you.
- On PR 8220, "a set no record holds refuses the operation" was in the text you approved as a whole ("it sounds simpler").
- The `OutputRunOnRecords` sentence is this unit's own text. It was never put to you.

### The walled body, operation by operation (likely)

Records in written order: A1's, then A11's, then B's. A1's record holds the part {A1, B2}. A11's record and B's record each hold the part {B2, A11}. Both parts are maximal, and A1's record comes first, so B2 joins A1's record and A11 stays where it is. The pair (B2, A11) is left between two parts.
- **A∪B and B∪A** (= A) **build.** B2 is discarded. The (B2, A11) pair meets only along x = 2, where the corner reads "sectors only touch" and records nothing. On the base, the unglued (A1, B2) pair built through the same corner.
- **A∩B and B∩A** (= B) **build**, with B's bottom on A1's record (Zero over B2's own extent). In B∩A, B's record comes first, so B2 keeps its own record and A11 joins it.
- **B∖A** is empty, as now.
- **A∖B** is the subtle one. Its result is a leaning top neighbouring the pit floor plus the level top. The floor is on A1's record and merges with A1 by key, so the crease moves to x = 2.
  - If the finish gate reads (A1 + floor, A11) as definitely apart, it builds.
  - If it reads that pair as undecided, it refuses with the ε lever (`MergeUndecidedAtRest`).
  - The head's `undecided: true` suggests the reading is undecided at this pose. The reading is taken at the face's datum, and A1's datum sits about 7ε off A11's record. **Either way, A∖B builds exactly when its result, built directly as a leaning slab ∪ a level slab abutting at x = 2, builds.** That consistency is the property that matters. The refusal comes from the reading PR 7926 approved, not from the set rule.

**Worked example (definite case).** Make the lean 0.5ε per unit, so the far ends are definitely apart. Then A∖B builds two top faces:
- x in [-50, 2] on A1's record;
- x in [2, 53] on A11's record.

The base built the crease at x = 1 instead, with the floor on A11's record. Both bodies are within ε of what you drew. Values never choose between two records that both hold (your PR 5780: the choice "is arbitrary"), so written order chooses.

**Two slabs and a block: still refuses (likely), at a later stage.**
- The chain {top 1, block bottom, top 2} splits into {top 1, block bottom} and {top 2}.
- The block's bottom shares area with top 2 but now wears another record. The corner stage reads two plane faces whose sectors overlap and are unglued, and refuses (`Coincidence(CornerCrossing)` or `CornerBound`).
- The base also refused this body. A single face lying on two distinct surfaces cannot be represented without a door that splits faces, and nothing builds one.

### Sentences that change

- `[topo.one-record.kept]`, from "An undecided reading passes a record over, and where no record holds the act refuses, whatever the order." to: "An undecided reading passes a record over. Where no record holds every face of a chain, the chain splits: a record's part is its own faces and those joined to them through faces it holds, the first record in the act's order whose part lies inside no other's keeps it, and the rest splits again. A half revolve, whose dihedral reading has already called its two caps smooth, refuses."
- `[topo.one-record.boolean]`, from "The pairs a record holds chain into sets of faces, and the door picks each set's kept record by the same rule; a set no record holds refuses the operation." to: "The pairs a record holds chain, and the door splits each chain into sets by the same rule; a pair the split leaves across two sets is read as a pair no record holds."
- `[topo.one-record.merge]`, from "a run no record holds refuses the call under both of the merge's regimes (`MergeCoplanarError::RunUnheld`)" to: "a run no record holds splits by `[topo.one-record.kept]`".
- `[topo.one-record.merge]` again, from "The Boolean's own output merge joins only runs on one record, which its glue door left them on, and refuses a run on more than one (`MergeCoplanarError::OutputRunOnRecords`): it decides no carrier pair from values on the pieces of faces the door declined whole." to: "The Boolean's own output merge reads no values: a run is neighbours on one record, which its glue door left them on; neighbours on two records are two surfaces, and whether they should be one face is the finish gate's reading."

### What the answer changes elsewhere (on top of the head)

- **Newly builds:**
  - The walled family's five non-subtract operations, and A∖B wherever its own result builds directly.
  - Generally, any short face of one operand flush between two faces of the other operand that the reading cannot tell are one carrier.
  - Smallest body: the walled body itself, A∪B, because B is the wall's top half.
- **Newly refuses:** no case found. The split only replaces `NoRecordHolds`, and its leftover pairs take the existing path for a pair no record holds. Of the refusals it can move later, the two-slabs-and-a-block body is the one known: it still refuses, at the corner stage.
- **Changes shape:** where a split builds, the written order picks which neighbour gets the short face (the worked example above). Before, the record was the base's census pick or nothing (the head's refusal).
- **Member order** (likely, not proved): the maximal parts do not depend on order; only the choice among parts that overlap does. A pair left between two parts that is undecided can only refuse where a stage meets it. I found no body that builds in one order and refuses in another, and I ran nothing.

**Reversible:** yes. A chain a record holds is untouched, so going back to refusing changes only the bodies that split.

**Alternatives weighed.**
- **(a) Keep the head and report the class.** Simple, but it refuses four operations whose results are an operand unchanged.
- **(b) Hold only pairs that share area.** This is the uncommitted experiment: 162 tests go red, and curved pairs have no positive overlap answer.
- **(c) Leave an unheld chain wholly unglued.** It refuses A∖B even in the definite case: the floor and A11 end on two records that hold together (`MergeableFacesAtRest`).
- **(d) Split greedily, without the "maximal" condition.** This can leave two neighbouring parts that one record holds together, which the finish gate then refuses.

**Confidence:**
- The premise correction: likely.
- That a split is the right final state: likely.
- That the walled body's five non-subtract operations build under it: likely. This rests on the corner reading "sectors only touch", as the base's unglued (A1, B2) did.
- A∖B's outcome: unsure. It turns on the finish gate's reading.

## For the orchestrator

- **Assumed, not checked: why the head says `undecided: true`.** I take it to be the datum reading of `[simple.conditioned]` / "Float rounding": a definite claim reads its extent from below, and A1's datum sits at x ≈ -24.5, about 7ε off. The 15ε far ends are past the band, but the reading does not certify them. If that holds, the split's leftover (B2, A11) is undecided, and A∖B ends at the finish gate. Trace `zero_against` for A11 against A1's record before quoting A∖B's outcome to Ev.
- **Unverified: what the finish gate's maximal-faces reading uses on the head.** If it still reads over a ball round both faces, it can call apart a pair that the door's reading calls undecided. That would be two descriptions of one question, a defect worth filing whichever answer is taken.
- **Off-question defect: the door chains pairs that only the boxes offer.** `decided_glue` chains every pair from `overlapping_pairs`, and their boxes meeting does not mean the faces meet. `touched` filters later rows only. The glue.rs module doc itself calls the box set frame-dependent, so the sets, and the head's refusals, can depend on the frame. A set should chain only pairs that meet (at a point, an edge or an area). File it against `glue.rs` `decided_glue` and `overlapping_pairs`.
- **Mislabelled refusal.** `OutputRunOnRecords` carries `KERNEL_DEFECT_ENDING`, yet in the experiment valid bodies reached it 74 times. It goes under this answer; under any other answer its ending is wrong.
- **For the build lane:**
  - The split needs `Set::kept` to return each candidate's held part, not only the first record holding the whole chain.
  - "Maximal" is containment among the candidates' parts.
  - After a part is taken, the rest must be re-chained, because it can fall into several chains.
  - A record worn both inside the chosen part and in the rest stays on the faces in the rest.
  - The n-ary door (stage 2) and the standalone merge's `RunUnheld` take the same split, so that one rule serves every act. The half revolve keeps its refusal, because its edge already stores "smooth".
- **Possible defect on the base, not checked:** the base's A∖B left an edge between A1's record and A11's record. By `rest_locus` that edge rests on their pair, whose line runs at x = 0, about 1 away from the edge's vertices. Check whether a near-parallel pair as an edge's description is a conditioning defect (DESIGN `[simple.conditioned]`). The split's crease at x = 2 has the same shape wherever it builds.
- **Not run:** any of the above. The tree is read-only and nothing was built. Every outcome is worked from the brief's measurements and the code paths named here.
