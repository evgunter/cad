## For Ev

**Position now (likely): I recommend B's answer, with one amendment.**
1. **At the door, only faces that share area must end on one record.** Where one record holds a whole chain, nothing changes. In a chain that no record holds, pairs whose faces only touch (along an edge or at a point) stay two surfaces, and no face moves on those links. Pairs that share area chain again, and a set of them that no record holds refuses, as now.
2. **The Boolean's output merge is the ordinary merge.** A run its reading decides one carrier across records is put on one record by your rule and merged. `OutputRunOnRecords` goes.
3. **The amendment.** DESIGN's sentence "Where its verdicts decide Zero, a union, a cut or a meet glues" changes, because (1) leaves some Zero pairs unglued. This is a change to ratified text, so it is your call.

Terms:
- *Record*: a surface description that faces wear.
- *Holds*: every face that would move onto a record reads Zero against it, over that face.
- *Pair*: two faces, one from each operand, that a record holds.
- *Chain*: pairs linked through a shared face. *Set*: the faces moved onto one kept record.
- *Touch only*: the faces' interiors are certified apart, so they meet along a boundary and nowhere else.

### What moved me

- **Written order would choose where the result's faces part.** My first answer split such a chain at the door, in written order. In the walled body (a leaning top A1 and a level top A11, with B2 the tool's bottom flush between them), that puts the pit's floor on the leaning top's record. The crease then sits at x = 2, where the base has it at x = 1. DESIGN, which you ratified, says "the written order decides only which description a glued face keeps". My split also let order decide the face partition. B raised this, and it stands against my first answer. I withdraw the split.
- **The split was made on the wrong faces.** The split decided at the door, on B2 as an operand face, one unit long. That is why B2 read Zero against both tops. In the result the floor is part of a face 52 long. B's answer leaves that decision to the output merge, which reads the result's own faces. Those are the faces whose being one surface is actually in question.
- **The output merge.** My first answer had the output merge read keys only, with the finish gate judging. B and C both answer that DESIGN's maximal-faces clause says "a boolean's output stage merges, on a Zero verdict between the carriers". They also point to the extent sentence you approved on PR 7926: a ruling of "apart" over two whole faces says nothing about pieces of them. So the merge's reading is a first reading of a different extent, not a second decision. I agree. **All three of us now agree on the output merge.** It acts as the ordinary merge, keeps by your rule, and its only refusal is `RunUnheld`.

### Objections, answered or standing

- **"Written order decides the partition" (B, against my first answer):** stands, so I dropped it. B's answer does not have this problem. Which faces join depends on neither order nor frame; order picks only the description.
- **"It leaves a Zero pair unglued, on the walled body the exactly coplanar (A11, B2)" (C):** this stood against my first answer. Against B's answer it partly stands. In the walled chain both touching pairs are left unglued, including (A11, B2), which reads exactly Zero.
  - My answer: an unglued touching pair puts no region on two descriptions. At a corner, sectors that only touch make no record; the base's unglued (A1, B2) built through that same path. The result's floor and A11 are then joined by the output merge on its own Zero reading.
  - So the Zero is not lost. It is acted on where the faces actually meet, in the result.
  - It does contradict DESIGN's "Zero glues" as worded. Hence the amendment. B says DESIGN does not change, and there I differ from B.
- **"Edge-only pairs are needed" (C):** answered. B's answer keeps them in every chain a record holds, which covers the three flush slabs, the 74 runs and the 34 corners. It drops them only from chains no record holds, which the door as built refuses outright.
- **"PR 8220 rejected two-record pairs inside the operation" (C, against Defer):** B's answer is not Defer, which would glue those pairs under their class while their faces wear two records. B's leaves the touching pairs of an unheld chain unglued, as two surfaces. So the hand-kept conversions PR 8220 rejected do not come back. Where B's answer and Defer differ is pairs that share area: B's still refuses them.
- **"Tools wider than the wall share area with both tops and refuse under every option but Defer" (C):** stands, and I accept it. A face that coincides with two distinct surfaces cannot be one record on any door that moves whole faces. That subfamily goes to you as a class under B's answer too (below).

### Where I still differ

- **From C (keep the door as built), the deciding fact:** do the later stages meet a touching pair of an unheld chain safely, in every member order? If yes, refusing A∪B, where B lies inside A and B2 never reaches the result, is a cost that buys nothing.
  - Part of this is measured already. With the two touching pairs left unheld, the experiment in the brief built A∪B, A∩B, B∪A and B∩A, and B∖A came out empty.
  - **Still to measure:**
    - the walled body in both operand orders under B's answer, checked by a per-stage trace that no corner escalates;
    - three flush slabs, one leaning so that no record holds the set, run as nested pair Booleans in all six member orders, built or refused alike.
- **From B, two points:**
  - **DESIGN's sentence.** I would amend `[coincidence.booleans]`: "Where its verdicts decide Zero, a union, a cut or a meet glues" becomes "glues the faces its verdicts decide Zero where they share area, and faces that only touch wherever one record holds what they chain; where none does, they stay two surfaces and the output merge reads them in the result". That sentence was approved on PR 6511, so it is your text.
  - **A∖B depends on one reading, which needs checking.** On the result, does the merge's reading over both faces (`planes_continue` over `pair_extent`, the same reading as the finish gate's check 12) call A1 and the floor apart, definitely?
    - If yes, A∖B is the base's body.
    - If it reads them in band, A∖B refuses at the finish (`MergeUndecidedAtRest`), as a leaning slab built directly against a level one would.
    - Settled by running that reading on the base's A∖B result, A1 against the floor.

### The final state, body by body (B's answer as amended)

| Walled body | As built | Recommended |
|---|---|---|
| A∪B, B∪A | refuse | build (10 faces, volume 104) |
| A∩B, B∩A | refuse | build; the bottom keeps B's own record |
| B∖A | refuses | empty |
| A∖B | refuses | the base's 7 faces (floor merged with A11; A1 its own face), if the reading above is definite |

- **Two slabs and a block:** refuses in every operation. The block's bottom shares area with both tops. The base refused it too (sure).
- **Newly builds against the tree as built:**
  - A face that only touches two faces no one record holds. The smallest example is the walled body's A∪B.
  - Runs that the output merge used to refuse with `OutputRunOnRecords`.
- **Newly refuses against the tree as built:** none at the door (sure, by construction). A later stage may refuse where the door refused first.
- **Report to you under PR 7140:** the walled family against the base. Its wider-tool members still refuse (`NoRecordHolds`, area pairs), and A∖B refuses where the reading above is in band. The smallest example is the walled body with the tool 0.5 wider than the wall on the leaning side.

### Text, quoted and rewritten

- `[topo.one-record.boolean]`, from "The pairs a record holds chain into sets of faces, and the door picks each set's kept record by the same rule; a set no record holds refuses the operation." to: "The pairs a record holds chain into sets of faces, and the door picks each set's kept record by the same rule. In a chain no record holds, pairs whose faces only touch are two surfaces and move nothing; pairs whose faces share area chain again, and such a set no record holds refuses the operation. Faces only touch where a reading certifies their interiors apart; a pair without that certificate shares area."
- `[topo.one-record.merge]`, from "The Boolean's own output merge joins only runs on one record, which its glue door left them on, and refuses a run on more than one (`MergeCoplanarError::OutputRunOnRecords`): it decides no carrier pair from values on the pieces of faces the door declined whole." to: "The Boolean's own output merge is this merge: a set's pieces arrive on one key, and a run it reads one carrier across records, on the result's faces, is the act followed by the surgery, kept by `[topo.one-record.kept]`."
- DESIGN `[coincidence.booleans]`: as above.

**Reversible:** yes. The change is how the door forms sets, one mode of the merge, and one DESIGN clause.

**Confidence:**
- B's door and the ordinary output merge: likely.
- That the DESIGN sentence must change: likely.
- That A∖B is the base's body: unsure until the reading is measured.
- That my first answer's split is wrong: sure.

## For the orchestrator

- **Agreement among the three:** all three now agree on the output merge (the ordinary merge, `OutputRunOnRecords` goes). The door is now two against one: B and I for touching links staying two surfaces, C for keeping the refusal. The one fact between us and C is whether later stages meet unglued touching pairs safely in every order. The probes are named above. C's own owed probe, three flush slabs with one leaning in all six orders, is the same one.
- **Unresolved between B and me:** B leaves DESIGN `[coincidence.booleans]` unchanged. I read its "Zero … glues" as contradicted, which is C's objection. Before this goes to Ev, check its provenance (PR 6511 by the brief's chain; `git log -S` is shallow here).
- **Owed for B's door (B's own caveat):** a touching certificate. `glued_pair_overlap` answers (A1, B2) `CarrierTilt`, so it cannot serve as is. B proposes reading in the chart of the holding record, starting from `census::planar_interiors_meet`. Without a certificate a pair counts as sharing area, so the walled body would still refuse.
- **Off-question, raised by both B and me:** `decided_glue` chains pairs offered by box overlap. B notes that even under the recommendation a face touching nothing can be moved where a record holds its chain, which depends on the frame. File it under `work/oneround/`.
- **From C, worth keeping:** `NoRecordHolds { undecided: true }` names no lever (D10). Its recourse text also points at faces that may never meet.
- **Not run:** nothing was built or run.
