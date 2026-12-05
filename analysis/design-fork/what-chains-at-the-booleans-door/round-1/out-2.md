## For Ev

**Recommendation (likely).** Two changes that go together.

1. **Only faces that share area must end on one record.** Faces that merely touch, along an edge or at a point, end on one record when one record holds their whole chain, exactly as your rule does today. When no record holds the chain, those touching faces are not one surface: nothing moves on those links and they stay two surfaces. The operation refuses only when faces that *share area* have no record holding them all.
2. **The Boolean's output merge is the ordinary merge.** Where two faces of the result read one carrier across an edge and wear two records, it puts them on one by your rule (the first record, in the result's face order, that each moving face reads Zero against) and merges. The refusal `OutputRunOnRecords` goes.

Terms.
- *Record*: a surface description that faces wear. A record *holds* a face when the face reads Zero against it, over that face.
- *Pair*: a face of each operand that one of their two records holds. *Chain*: pairs linked through a shared face. *Set*: the faces the door moves onto one *kept* record.
- *Door*: where the Boolean reads its operands before it cuts anything. *Output merge*: the Boolean's last stage, which joins neighbouring faces of the result that are one surface.
- *Band*: at ε = 1e-9, up to ε is Zero and ε to 10ε is undecided.

**The premise, corrected.**
- "One carrier pair by pair" says more than was read. Under your rule a pair's verdict is "this record holds that face". B2 is held by A1's record and by A11's record: two verdicts about two records, and nothing was ever read that puts A1 and A11 on one surface. `[topo.one-record.token]` says "two verdicts never compose into one neither decided"; the chain composes them, finds no record, and refuses.
- The door refuses before the Boolean knows whether the result holds the faces at all. In A∪B the block is inside A's wall and B2 is discarded, yet the union refuses.
- By reading, not run: a chain's links are pairs whose *boxes* overlap and that a record holds. Nothing tests that the faces touch before they chain (`decided_glue` takes `overlapping_pairs` straight into `Set::chained`). So the refusal depends on the frame. The walled body with the tool 0.2 short of A1 has no (A1, B2) pair when axis-aligned; turned 45° about z the boxes overlap, B2 chains to both tops, and it would refuse.
- The merge sentence calls a merge's reading "a second decision of what the door declined". By the sentence you approved in PR 7926 ("a definite sign [stands] over any extent that holds the one it was read over; a verdict used otherwise reads the extent it is used over"), "apart" read over two whole faces says nothing about their pieces. The merge's reading is a first reading of another extent. DESIGN's maximal-faces rule also says "a boolean's output stage merges, on a Zero verdict between the carriers".

**The final state.**
- **A set at the door.** Pairs chain as today. Where a record holds the whole chain, the chain is the set and nothing changes: same kept record, same act. So every body the built rule builds comes out the same.
- **A chain no record holds** is not one surface. Each of its pairs is read once more: do the two faces share area?
  - *They only touch.* The pair is not one carrier. Both faces keep their records, and every later stage meets two surfaces.
  - *They share area.* These pairs chain again, each such set keeps by the rule, and a set no record holds refuses the operation, as today and in every order.
  - The reading is taken in the chart of a record that holds the pair. Two faces "only touch" only where it certifies their interiors apart (for planes, the at-rest reading `census::planar_interiors_meet` does this). A pair with no certificate counts as sharing area, so sphere, cone and torus pairs, which have no such reading yet, behave as built.
- **What it makes true.** One region of the result never has two descriptions. Which faces join does not depend on written order or on the frame; only the kept description depends on order. The door refuses a subset of what it refuses as built (sure, by construction).
- **What it leaves possible.** Two flush faces of the result on two records with an edge between them, where neither record holds both. That is what the base builds for A∖B. The at-rest check reads such a pair over both faces and refuses it only in band, as it does now.
- **The output merge.** One merge, with no Boolean-only mode. Faces of a set arrive on one key. A run that reads one carrier across records is put on one record by the rule and merged; a run no record holds refuses (`RunUnheld`, as in every other merge).
- **Reversible:** yes. It is the door's set-forming and one flag of the merge.

**The walled body** (A1 the leaning long top, A11 the level long top, B2 the block's bottom between them).
- At the door: the five pairs that share area act as built. The chain {A1, A11, B2} has no record; both its pairs only touch, so nothing moves.

| Operation | As built | Recommended |
|---|---|---|
| A∪B | refuses | 10 faces, volume 104, as the base |
| A∩B | refuses | 6 faces; the bottom keeps B's own record (the base put it on A11's) |
| B∪A, B∩A | refuse | build |
| B∖A | refuses | empty |
| A∖B | refuses | 7 faces as the base: the pit's floor merges with A11, A1 stays its own face |

- All rows but the last were measured in an uncommitted experiment that left these two pairs unheld. There A∖B stopped at `OutputRunOnRecords`, the floor on B's record beside A11. Change 2 lets it finish: floor and A11 read Zero over both, A11's record is first and holds the floor. Not run.

**Two slabs and a block** (tops leaning ±1ε per unit, the block resting across both). The block's bottom shares area with both tops and no record holds the three, so it refuses in every operation and order, as built; the base refused too. That is right while the door moves whole faces: the bottom would have to be cut along the crease and each half put on its own top.

**Other bodies whose outcome changes.**
- *Newly builds, against the tree as built:* any face touching, without sharing area, two faces that no one record holds. The walled body is the smallest I can name (33 of the 310 measured results). Also the turned body above.
- *Newly builds (by reading; not run, and I could not check its earlier stages):* two long bars crossing at right angles, each top leaning 1ε per unit along its own length, intersected. Neither whole top holds the other; the result's top is two small triangles that read one carrier. As built that is `OutputRunOnRecords`.
- *Newly refuses:* none at the door. A chain left as two surfaces reaches later stages that may refuse on their own readings, where the built door refused first.

**Text I would change.**
- `[topo.one-record.boolean]`. You approved the rule on PR 7926; the chain and its refusal are in that rule's text ("Where no candidate holds, the act refuses"), and you said the rule would probably change again. Now: "The pairs a record holds chain into sets of faces, and the door picks each set's kept record by the same rule; a set no record holds refuses the operation." Becomes:
  > The pairs a record holds chain into sets of faces, and the door picks each set's kept record by the same rule. A chain no record holds is not one surface. Its pairs whose faces only touch, along an edge or at a point, are not one carrier: their faces keep their records and are two surfaces to every later stage. Its pairs whose faces share area chain again, and such a set no record holds refuses the operation. Two faces only touch where a reading in the chart of a record that holds the pair certifies their interiors apart; a pair with no such certificate shares area.
- `[topo.one-record.merge]`. Agent text from this unit. PR 8220 listed it under "settled without a ruling, for your information" as "joins only runs already on one record", and did not say the operation refuses otherwise. Now: "The Boolean's own output merge joins only runs on one record, which its glue door left them on, and refuses a run on more than one (`MergeCoplanarError::OutputRunOnRecords`): it decides no carrier pair from values on the pieces of faces the door declined whole." Becomes:
  > The Boolean's output merge is this merge. Its glue door left each set on one record, so a set's pieces reach it on one key; a run its margins decide one carrier across records is read on the result's faces, which the door never read, and is the act followed by the surgery like any other.
- `[topo.one-record.token]`, `.kept`, `.act`, `.rest` and DESIGN do not change: `.kept` still refuses a set no record holds, and a set is now only what must be one record. The refusal's own words ("one surface pair by pair") become "share area pair by pair".

**Alternatives.**
- **Keep the clause as written.** Every chain must be held or the operation refuses.
  - For: the simplest rule; it refuses the same in every order.
  - Against: it refuses A∪B with B inside A; its recourse ("bring the faces onto one surface, or apart") points at A1 and A11, which never meet and are a valid body as they stand; and the refusal depends on the frame until the door learns which faces touch.
  - If you take it, the class to accept is: a face touching two faces that no one record holds.
- **Join greedily.** In a chain no record holds, touching pairs join in written order while a record still holds the set. B2 joins A1, first written, and stays apart from A11.
  - For: one stray face does not leave a long chain of flush tops unjoined.
  - Against: in A∖B the crease then sits at x = 2 where the base has it at x = 1. Written order would decide the face partition, where DESIGN lets it decide "only which description a glued face keeps".
  - I lean against it, and it is close. It can be added later without making any body refuse.

**Confidence.**
- Only faces that share area must end on one record: likely.
- Leaving a chain no record holds unjoined, over joining greedily: likely, and close.
- The output merge as the ordinary merge: likely. That its refusal was never put to you as a decision: sure.
- The door refuses only what the rule as built already refuses: sure.
- A∖B finishing as the base's body: likely; not run.
- The frame dependence: likely; by reading.

## For the orchestrator

**Assumed or not checked.**
- Nothing was run or built. Every outcome "under the recommendation" is by hand, except the walled body's five operations the brief's experiment measured with the two edge-only pairs unheld.
- The band's K = 10 is taken from PR 7926's body, not from the tree.
- The checkout is shallow, so provenance is from the PR bodies and Ev's two comments; `git log -S` reached only this unit's own commits.
- That `glued_pair_overlap` can serve as the "interiors apart" reading: it cannot as it stands. It answers (A1, B2) `Err(CarrierTilt)` because its premise is the old agreement over the pair's own extent. Unless the reading is taken in the chart of the record that holds the pair (7v1 for (A1, B2), 14v1 for (A11, B2)), both pairs count as sharing area and the walled body still refuses. `census::planar_interiors_meet` (whose `Ok(false)` is a certificate) is the plane reading I would start from.
- That later stages build with flush edge-only pairs left on two records: measured on the walled body only. The brief's "34 escalations at flush corners no longer glued" says corners can refuse there. Under the recommendation that path is reached only by chains the built door refuses, so it cannot newly refuse; it can refuse in one operand order and build in another, which DESIGN `[operations.operators]` calls a kernel defect, so it wants a probe over orders.
- The crossing-bars body is by reading only; an earlier stage may refuse it first, on either tree.

**On the brief.**
- "Read as one carrier pair by pair" is the built refusal's own wording; the premise check above is my correction to it.
- The brief calls the merge sentence unapproved. More exactly: PR 8220's body carries its first half as information, and Ev's answer covers that PR; the refusal is what was never stated to Ev.
- The brief does not say that the door's pairs come from box overlap. That is what makes the refusal frame-dependent, and it bears on the answer.

**Stage 2 and sibling text.**
- The n-ary door forms sets the same way ("once per set of faces its pairwise verdicts chain together", DM4 in `crates/editor-core/REFERENCES.md`); the same sentence changes there with stage 2.
- The merge's own `RunUnheld` is the same shape (a run is a chain across edges) and is left as it is here. It is rarer: the merge's links are read over both faces, so in a run of three the middle face's record holds the other two, and an unheld run needs a path of four or more. Worth a row, not this question.
- `ops.rs` keeps `merge_coplanar_faces_unjoined` for fold steps; under change 2 the pair Boolean calls it too, and `merge_coplanar_faces_one_key`, the `one_key` flag and `MergeCoplanarError::OutputRunOnRecords` go.

**Defects found off the question** (not filed: this lane writes one file).
- `boolean/glue.rs`, `decided_glue`: pairs are held, chained and acted on from box overlap alone. Besides the frame-dependent refusal, a face that touches nothing of the other operand can be moved onto its record where a record holds the chain, so which record a face wears depends on the frame. Belongs under `work/oneround/`. The recommendation removes the refusal half, not the moved-face half.
- `merge_faces.rs` module doc still says a run keeps "the one alone also worn by faces outside the run, else its arena-first member's, fixed rules that read no values"; `one_record_of_run` now keeps by the rule.
- `boolean/ops.rs` module doc ("The merge output stage (F7)") says cross-operand numeric coplanarity "is honestly left unmerged (the coincidence ladder has no numeric rung)", which is true of neither tree.
- `BooleanError::NoRecordHolds` renders "Recourse: bring the faces onto one surface, or apart past ε_input" for a set whose faces may never meet; if the clause is kept as written the recourse needs to name which link to break.
