## For Ev

**Decision (likely).**
- **Before the fold, at the n-ary door, the union decides one surface record for each group of member faces.** A *group* is the member faces that its pairwise one-carrier verdicts chain together.
- **The record kept is the earliest-listed member's record that every face of the group reads Zero against, each face read over itself.** If no record of the group passes, the union refuses.
- **Each fold step carries that decision** (the records and the faces read) **and checks each act against it by keys.** An act that reaches outside it is a kernel defect. The step reads no carrier.
- **Two ratified texts change, and both need you:**
  - DM4's fold paragraph;
  - `[topo.one-record.token]`, which gains "every moved face is read against the kept record". That covers the merge's run as well.
- **On PR 7634, I now recommend replacing the middle clause of sentence 2** with the wording another report proposed (point 3 below).

**Terms.**
- **Record:** a surface record, which faces wear.
- **Kept record:** the record the faces of a group end up on.
- **Admissible record:** a record of the group that every face of the group reads Zero against, each face read over its own extent.
- **Star:** reading each face against one candidate record. **All pairs:** reading every pair of records in the group.
- **Use:** an act's claim that what it moves lies inside a verdict's records and read-over faces. It is checked by keys and covers, and decides nothing.

**What moved me.**
- **The defect is the record, not the extent.**
  - The other two reports showed it, and one of them ran it on this branch. With three slabs and flush tops, the order C, A, B leaves the top on C's tilted record. A's verdict against B is then acted on against C's record, which nobody read. At L = 100 that gives `OneRecordUncertified`; order A, C, B panics in `overlap::place`.
  - My first report half-had this as "correction 2" and led with the grown face. Growth is not needed; re-recording is enough. I drop growth as the headline.
- **Point 3.** Test: DM4's own sound case, a Zero read over a whole face and then used over a piece of it. Read literally, "a verdict used over more or less reads the extent it is used over" forbids that reuse, yet it is sound: a Zero bounds every point of the region it was read over. My first-round reason to keep the clause was "this is the reader it covers". That reader is covered just as well by the replacement:
  > A Zero stands over any part of the extent it was read over, and a definite sign over any extent that holds the one it was read over; a verdict used otherwise reads the extent it is used over.
  
  The two earlier worked cases still come out right under it:
  - A corner Zero used over a whole face is "used otherwise", so it reads the face.
  - A definite sign read at 0.01 does not stand inside a ball of 0.001.

**Point 1: where the missing readings are taken. Split; I hold "before the fold".**
- **The test is DESIGN `[operations.operators]`:** "an order that refuses where another builds is a kernel defect". It is agent-written (PR 5494, D′), and you approved it.
  - Body: three boxes. Top F at 0, top G at 0.9ε, and H resting on G at 1.8ε.
  - With the step reading what nobody read: listed F, G, H, step 2 reads H against F's record at 1.8ε, which is undecided, so it refuses. Listed G, H, F, it builds.
  - So reading at the step is order-dependent by construction: what a step moves, and onto which record, depends on the order.
  - Reading at the pass, over whole member faces, is not.
- **The objection that the pass must predict the fold (what survives, what merges).**
  - The pass does not predict moves. It assigns each member face the record it ends on.
  - Every piece of that face inherits the record and lies inside a face that was read, so a Zero read over the face stands for the piece (point 3's text).
  - The fold's census for carried pairs goes away: a step moves onto the group's record.
  - That is one description of the decision, not two. The step keeps only the use check, as a defect detector.
- **The objection that this reads whole member faces where the fold keeps a piece.**
  - True. It over-refuses exactly where a member face's discarded part lies past the band from the kept record while its kept part does not.
  - That is the price of order-freedom, and I accept it.
  - Test body for anyone measuring: a block top tilted so that the part buried inside another member stands 2ε off, and the exposed part 0.5ε.
- **"DM4 already accepts step decisions for three-member coincidences."**
  - Its text decides vertex and edge identities at a step, but it spells them "so it is one row in every order".
  - It accepts no carrier-pair decision at a step: "decides no pair again".
  - So it does not license this case.
- **Whose words DM4's purpose is in.** "So a piece is never judged at its own extent" is agent-written (commit `8b6bcfc148`, PR 4323), approved with "sounds good!", alongside your own words asking for order-independence tests. The purpose that is in your words is order independence. It favours the pass.

**Point 2: star or all pairs, and which record is kept. Settled by one body.**
- **Body:** a plate P at 0 with two patterned blocks, U at +0.9ε and D at −0.9ε. U and D never touch.
  - **Star to the earliest-listed record:** builds when P is listed first. It refuses when U or D is first, because the other block reads 1.8ε against it. That is order-dependent, which DESIGN calls a defect.
  - **All pairs:** U against D reads 1.8ε, so it refuses in every order. The body nonetheless has a right answer: keep P's record, and every face then lies within 0.9ε, so it meets `[tolerance.epsilon]` in your words ("make all geometry correct to within epsilon"). Same for the three boxes above: G's record serves.
  - **Star to the earliest-listed *admissible* record:** builds in every order, keeping P (or G).
- **Recommended: the earliest-listed admissible record.**
  - It reads the same pairs as all-pairs, and refuses only where no record of the group serves.
  - Written order then chooses among admissible records only, which is all DESIGN lets order decide ("which description a glued face keeps").
  - An undecided reading only makes a candidate inadmissible. The result rests on Zero readings alone.
  - If no candidate is admissible, the union refuses on the closest candidate's reading, as its lever.

**Point 4 (likely: read, not run).**
- **Yes, the merge's run has the same defect.**
  - `merge_coplanar_faces` forms groups as connected components of `faces_continue`, which reads two faces across one edge.
  - `one_record_of_run` then moves every record of the run onto one kept record.
  - So a staircase F1 to F2 at 0.6ε and F2 to F3 at 0.6ε puts F3 on F1's record at 1.2ε, which no reading made.
- **The seam verdict has the same gap.** `one_record_across` moves `moved_closure`, and `edge_wedge_read` did not read past the two faces.
- **So the rule belongs in `[topo.one-record.token]` for every act, stated positively:** "every face a token moves is read against the kept record, over that face". "Two verdicts never compose into one neither decided" then follows; on its own, the negation does not say what to read.
- The admissible-record rule above serves the merge's run as well.
- The token text is agent-written (commits `215165e60d`, `f8fbcfe3f9`, 2026-11-10/11). Changing what it decides is yours.

**Is my earlier argument answered?**
- On extent versus record: yes. I move to the record.
- On keeping the middle clause: yes. I move to the replacement.
- On the pass over the step: not answered. The order body above stands against reading at the step.
- On "the earliest-listed admissible record": the other pass-side report reads all pairs instead. The plate ± blocks body separates the two.

**Confidence.**
- That the defect is the record: sure, from the run reported to me.
- Pass over step: likely.
- Earliest-listed admissible record: likely.
- The replacement clause: likely.
- The merge's run defect: likely.
- That no wrong body comes out on planes today: likely. Curved faces and tangencies are unchecked.

## For the orchestrator

- **I ran nothing this round.** I read the probe's table as reported. The merge's run claim comes from reading `merge_faces.rs` (`merge_coplanar_faces_staged`: neighbours from `faces_continue`, then a DFS into groups, then `one_record_of_run`).
- **What the unit in flight can build now, needed by every final state:**
  1. **A one-carrier verdict type.** Private fields: the records it relates, the faces it was read over with their covers, its relation and its margin. The reading doors are its only mint: the glue door, the n-ary door's group reading, the merge's run, and the seam.
  2. **`OneRecord` minted only from that verdict.** Its moved set is checked by keys and covers: each moved face wears one of the verdict's records and descends from a face it read. A miss is a typed kernel defect.
  3. **`GivenDecision::Rest/Continuation` carries the verdict value, not a class.** `GlueVerdict` gains its records and read-over faces.
  4. **A record lineage beside the area lineage:** which member record each accumulation record is.
  5. **The actors take a use, not a `CarrierRelation`:** the lump's keep-one (`tables::surviving_copy`, `lump_keeps_one`), `GluedPairs::glued_relation`'s callers, `overlap::place`'s held point, and the act.
- **What waits for Ev:** whether the missing readings are taken at the pass or at the step, and the kept-record rule.
- **Not checked:** curved one-carrier pairs and given tangencies (no write gate stands in their way); the editor's replay, the census and the split's per-vertex rule.
- **The other report's defect list stands, and I agree with it:**
  - `bool_vertex_face_side` reads past the joining face;
  - the `overlap::place` panic;
  - `OneRecordUncertified` is reachable;
  - the lineage doc;
  - `work/borders/union-pairwise-verdicts-that-disagree-through-lineage-refuse-as-a-kernel-defect.md` has the same root.
  
  Add the merge's run and the seam closure to it.
