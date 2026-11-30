## For Ev

**Decision (likely).** The missing readings belong at the n-ary door, before the fold, over sets of member faces: each set is the member faces the union will leave on one record. One rule governs every act that puts several records on one, whether in the union's fold or in the merge's run:
- Take the records in the act's order (the members' list order for the union).
- The kept record is the first one that every other record in the set reads Zero against. Each such reading is taken over the faces that would move.
- Where no record qualifies, the act refuses. That refusal is the same in every member order.

A fold step carries the decided act and decides nothing. Three texts change:
1. **DM4's paragraph:** from one verdict per pair to one act per set.
2. **`[topo.one-record.token]`:** it gains the rule above, which includes "two verdicts never compose into one neither decided".
3. **PR 7634's middle clause:** replaced by the monotone wording (point 3).

**Terms.**
- **Record:** a face's surface record.
- **Set:** the member faces that the pass's one-carrier verdicts chain together.
- **Kept:** the record the set ends on.
- **Moves:** a face that changes record.
- **The pass:** DM4's pairwise judgement before the fold.
- **Band b:** the tolerance band.

**What moved me.**
- **Which record is kept** (from the report that recommends the pass decide the act). In round 1 I kept the earliest-listed record and read every pair, refusing where any pair was apart. That refuses cases where one record holds every face. Keeping the first record everyone reads Zero against builds those cases, and still does not depend on order.
- **Over what each reading is taken** (from the same report, and Ev's `[tolerance.epsilon]` ruling on PR 5737: "meter an angle in whatever way is required to make all geometry correct to within epsilon"). In round 1 I read over a ball enclosing both faces. Now each reading is over the face that moves. That is the geometry that must end within ε of the kept carrier.
- **PR 7634's middle clause** (from the report that recommends step reads). My round-1 "no change" was wrong: the literal clause forbids the fold's own sound case (point 3).

**Point 1: where the readings are taken. Before the fold (likely).** The argument against reading before the fold is that the pass would have to predict what the fold moves (what survives, what the merge joins). It does not have to, provided each reading covers the whole member face:
- Every fragment a step moves lies inside a member face of the set.
- Every record a step's faces wear is a record of the set.
- The step's output merge across distinct records meets only adjacent faces of different members. Their boxes meet, so the pass has already judged them, and they are already in a set (likely).

Nothing about the fold is described twice. The pass gives the set and the kept record; the fold only says which fragments survive, and that does not matter here. The pass can read two records whose boxes do not meet. A carrier-pair reading needs faces, not an overlap. Today's pass simply does not ask for that reading.

**The test that decides point 1** is the probe already run on this branch: three slabs, C tilted 0.5ε per unit on [−1, 0.5], A level on [0, 1], B level on [1, 1+L].
- **Today:** the outcome depends on order. One order builds; others refuse undecided, end in `OneRecordUncertified`, or hit a debug panic.
- **Step reads at the ordinary door:** in order C, A, B at L = 100, the top wears C's record when B joins. The step reads B against it, finds 50ε, and refuses or keeps two faces. In A, B, C it builds. That is still dependent on order, which DESIGN `[operations.operators]` calls a kernel defect.
- **Reading before the fold:** C and B each read Zero against A's record over their own faces, so A's record is kept in every order. All four orders build the right body.

DM4's three-member clause is not a precedent for step reads. It covers a step's incidence rows for cells the fold itself made (a seam lying in a third member's face), which nothing before the fold could read. A record pair is not such a thing: the pass holds both records from the start.

The order-defect sentence decided PR 5737. Both designers cited it there, and you adopted the n-ary door it argued for. I could not find the commit that wrote it (`-S` finds nothing; it is probably wrapped).

**Point 2: a star around a kept record that is found by reading.**
- **Plate with blocks at +0.9b and −0.9b:**
  - Every-pair reading refuses in every order. That was my round-1 position, which I withdraw.
  - A star around the earliest-listed record builds when the plate is listed first and refuses when a block is.
  - A star around the first record every face reads Zero against keeps the plate in every order and builds.
- **The probe's staircase of unit bricks 0.6ε apart:**
  - Three bricks: the middle record qualifies, so they build in every order. Today they refuse at the third brick (margin 1.2ε).
  - Four bricks: no record holds all of them, so they refuse in every order, at the pass, with the reading's own lever.
- **Open sub-case (unsure):** two faces of one set that the pass read as Distinct (the two blocks overlapping each other, 1.8b apart). After the act both lie within ε on the plate's record. I lean to refusing: the union's own rows would otherwise contradict its result.

**Point 3: replace the middle clause** with "A Zero stands over any part of the extent it was read over, and a definite sign over any extent that holds the one it was read over; a verdict used otherwise reads the extent it is used over."
- **Test:** the lump keeps one copy of a piece of a member face on a Zero read over the whole face. The literal clause ("used over … less reads the extent it is used over") demands a fresh reading there, which is exactly the reading DM4 forbids.
- **Why the replacement is sound:** the lever bullet already says a Zero reads its extent from above, so it bounds every part of that extent. A definite sign has points apart inside its extent, so it still holds over any extent that contains it.
- **Sentences 1 and 3** stand.

**Point 4: yes, and the merge's run has the defect (sure on shape, by reading; outcome not run).**
- `merge_coplanar_faces` builds runs from `faces_continue` across each shared edge.
- `Body::one_record_of_run` then moves every record of the run onto one kept record (`kept_of`, else the first face's record). It never reads any record against the kept one.
- Three adjacent faces F1–F2–F3, each pair within band and F1 to F3 not, put F3 on F1's record unread. That is the same composition at a single body.
- The same rule fixes it: keep the first record the run's faces read Zero against, else refuse.
- So the rule belongs at token level, not in the Boolean bullet. With `[topo.one-record.token]`'s "read once, over the decided faces and every moved face" (already ratified), it binds every act. The half revolve's two caps are a single pair and already comply.

**Point 5: what the unit builds now, which every final state needs.**
1. **A one-carrier verdict type** with private fields: its two records, the faces it was read over (as their cover), its relation and its margin. Its one mint is the carrier-pair door's reading.
2. **`OneRecord`** is minted only from such verdicts. A token for a set holds its verdicts, one per moved record against the kept record. It no longer holds a bare face set and key census.
3. **`GivenDecision::{Rest, Continuation}`** carry that verdict instead of nothing. `fan::meeting` and the lump take it in their signatures, not a bare `CarrierRelation`.
4. **A record lineage across the fold:** which member record each accumulation record is. Every final state on the table needs it, both to say "the pass's kept record" in a step's keys and to check coverage.

Where the readings are taken waits for your answer; none of the above does.

**Confidence.**
- Before the fold, with the kept rule above: likely.
- The merge's run has the defect: sure on shape; outcome unrun.
- Replacing the middle clause: likely.
- The sub-case of a set holding a pair read Distinct: unsure.

## For the orchestrator

- **Not run by me.** The order results for the slab, staircase and plate cases under my final state are worked by hand from the probe's geometry. Running `gvprobe` again after the change is the check.
- **To confirm before Ev:**
  - That a step's output merge never decides continuation across records the pass did not judge. My argument is that adjacent faces of different members have boxes that meet; same-member pieces share a record.
  - Whether the pass's pair booleans record flush continuations as glue rows, which `GlueVerdict::of_rows` keeps.
- **For the unit:** `one_record_of_run` (`crates/topo/src/one_record.rs`) is a second site needing the read-against-kept rule. It belongs with the token change, not the fold.
- **Agreements with the other two reports:** the closure in `moved_closure` moves same-record neighbours that the verdict did not read (the half-revolve `one_record_across` case one report raised). The token rule covers it. The off-question defects the step-read report lists (`bool_vertex_face_side` far past the face; the holdings panic in `overlap::place`) stand independently; I agree they should be filed.
- **Provenance:** I could not find the commit that wrote DESIGN's order-defect sentence. The fork log row 199 (PR 5737) shows both designers relied on it and Ev adopted the door it argued for.
