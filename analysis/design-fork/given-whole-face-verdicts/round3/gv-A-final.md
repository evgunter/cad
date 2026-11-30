## For Ev

**Decision (likely).**
- **Where the readings happen:** the n-ary union takes them at its door, before the fold.
- **What gets read:** the pass's one-carrier verdicts chain member faces into *sets*. The union leaves each set on one surface record. Each face of the set is read against the kept record, over that face.
- **Which record is kept:** the earliest-listed member's record that every other face of the set reads Zero against. If no record qualifies, the union refuses, in every member order.
- **What the steps do:** each fold step carries the set's decision. It checks every act against it by keys and decides nothing.
- **Scope:** the same rule binds every act that puts several records on one, including the merge's run.

**Worked body.** A plate at 0, with blocks at +0.9 and −0.9 of the band.
- Today it refuses in all six member orders.
- Keeping the earliest-listed record would build it only when the plate comes first.
- Reading every pair refuses it always.
- The rule above keeps the plate's record in every order. Every face then moves at most 0.9ε, which meets your `[tolerance.epsilon]` ruling.

**What was run and what was not.**
- *Run on this branch, on today's code:*
  - three slabs: order-dependent; one order panics, one ends in `OneRecordUncertified`;
  - the ± plate: refuses in all orders;
  - the three-box chain: refuses in all orders;
  - a merge of three walls: builds with a corner 0.90ε off a record no one read against it.
- *Not run:*
  - the proposed rule itself, which is not built (every "builds in every order" above is worked by hand);
  - curved carriers;
  - a given tangency, which moves no face and so meets no write gate.

**Your PR 7140 condition.**
- *Bodies that would newly build:* the ± plate, the three-box chain, and a three-brick staircase (today it refuses at the third brick).
- *Bodies that would newly refuse:* I know of no class that builds today and would refuse. One candidate: a member face whose discarded part strays past the band from the kept record while its kept part does not. Unmeasured.

**Texts.** I sign T1, T4 and T5 as worded. T2 I would word differently, and T3 needs a sentence I supply.
- **T2:** "that holds every face it is glued to" should read "that holds every face of its set". A glue relates two faces; the rule is about the whole set.
- **T3,** added to `[topo.one-record.kept]`:
  > For an n-ary operator's set and for a merge's run the kept record is read, not counted: the first record, in the members' list order (for a run, the order the merge meets its faces), that every other record of the set reads Zero against over the faces that move. A set no record holds refuses.
  
  The page's "One rule computes it for every act" then becomes "for every other act".
- **T4** is already ratified text that has to change. The clause "the verdict is read once, over the decided faces and every moved face" is replaced, not kept beside the new sentence.
  - The old clause reads over the kept side's face too, which is the ball of both faces. That conflicts with (ii), the star reading over each moved face.
  - This narrows the pair Boolean's reading as well. Bodies such as the small tilted block on a long plate, which refuse today, would then build. That is your PR 5737 tilt.
  - In the Boolean bullet, "so two verdicts never compose into one neither decided" moves to the token clause. Its first half ("a face an earlier token moved keeps the record it was left on") stays where it is.
- **T5:** both neighbouring sentences stand.
  - The divider sentence after it states where a verdict with no extent of its own is read, which is consistent.
  - Sentence 3 is consistent too: a carried set verdict that steps use over fragments holds its region.

**Difference I still hold: a set holding a pair the pass decided apart. I lean to refusing, as T1 does.**
- **Test body:** blocks U and D overlap each other on a plate and are tilted opposite ways. Each reads Zero against the plate over its own face, while U against D, over the ball of both, reads Distinct.
- **Building it:** the result is within ε, but the union's rows would state "apart" for two faces its result leaves on one record.
- **Refusing it:** this is fail-loud, rare, and reversible.

**Confidence.**
- Taking the readings at the door: likely.
- The star with the earliest record that holds every face: likely.
- That the merge's run has the defect: sure.
- T4's change of extent: likely.
- T5: likely.
- The apart-pair refusal: unsure.

## For the orchestrator

- **Per line:**
  - (i) SIGN. (ii) SIGN. (iii) SIGN. (v) SIGN. (vi) SIGN.
  - (iv) SIGN refusal, with the test body above; confidence unsure. Note that 1.8ε is undecided, so a pass that judged the pair would already refuse. The case only bites at more than 10ε over the ball of both, with each block within ε of the plate over itself.
  - (vii) SIGN. "One mint, the carrier-pair door" must cover the door's set readings and the merge's run readings: same door, called over a moved face against the kept record.
- **T1–T5:**
  - T1: SIGN.
  - T2: SIGN with "of its set".
  - T3: my sentence above, plus "for every other act" in the page's census sentence.
  - T4: SIGN, provided it replaces "read once, over the decided faces and every moved face". Otherwise the two extents conflict.
  - T5: SIGN.
- **The half revolve:** `one_record_across` moves `moved_closure` past the two faces `edge_wedge_read` read. T4's "over the faces it moves" makes the closure read, so it does not comply as it stands. The report that calls it "a single pair, already complies" missed the closure.
- **Open, from the report that ran the probe:** how the set's record reaches the first step that glues two of its faces, when it is a later member's. Its proposal is to move faces onto the set's record in member space before the fold. That is plausible. I have not checked it, and it bears on whether the pass's rows stay the union's rows.
- **The pair Boolean's census of keys:** it stays under my T3. Whether the pair Boolean should also take the first admissible record (A ∪ B against B ∪ A) is a follow-on question, not raised to Ev here.
