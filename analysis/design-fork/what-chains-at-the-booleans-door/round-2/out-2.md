## For Ev

**Position now (likely): the same recommendation, with three corrections taken from A and C.**

1. **Only faces that share area must end on one record.** Pairs chain as built. Where one record holds the whole chain, nothing changes. Where none does, the chain is not one surface:
   - a pair whose faces only touch (an edge or a point) is not glued and nothing moves; the two faces stay two surfaces;
   - pairs whose faces share area chain again, and such a set that no record holds refuses, in every order.
2. **The Boolean's output merge is the ordinary merge.** Neighbouring faces of the result that read one carrier on two records are put on one by your rule and merged. `OutputRunOnRecords` goes.

Terms.
- *Record*: a surface description faces wear. A record *holds* a face that reads Zero against it over that face.
- *Pair*: a face of each operand that one of their two records holds. *Chain*: pairs linked through a shared face. *Glued*: decided one carrier at the door, and so on one record.
- *Door*: where the Boolean reads its operands before it cuts.
- The walled body: A1 the long leaning top, A11 the long level top, B2 the tool's bottom lying between them.

**The three corrections.**
- **Which approved rule gives way (from C).** C is right that three rules cannot all stand on this body: (1) a pair decided Zero glues; (2) a glued pair is on one record before the operation reads past its door (PR 8220); (3) a face is read against a record over that face alone (PR 7926). My answer changes rule 1, the oldest. Rule 3 made Zero a relation between a face and a record, so one face can read Zero against two records, and "every pair decided Zero glues" can no longer always be met. It becomes "a pair glues where a record holds its set". Rules 2 and 3, the later redesigns, stand whole: glued still always means one record.
- **A class still comes to you (from C).** I said the only body still refusing was one the base refused too. That was wrong. A tool wider than the wall rests on both tops and shares area with each, so it refuses under my answer, and the base built it. That class is yours to accept under PR 7140: a face sharing area with two faces that no one record holds.
- **The reading is new (from A and C).** Telling "only touch" from "share area" needs a reading the door does not have. The overlap reading on the tree answers (A1, B2) "tilted", not "touching". It has to be taken in the chart of the record that holds the pair.

**What each objection comes to.**
- *"Area-only links are unbuildable; 162 tests go red" (A, C).* Answered. That experiment dropped edge-only pairs everywhere. I drop them only inside a chain no record holds, which as built refuses outright. Wherever the built rule builds, nothing changes.
- *"The overlap reading has no answer for the pairs that matter" (C).* Stands as work owed. For planes the at-rest reading `census::planar_interiors_meet` gives the certificate once both faces are read in the holding record's chart. For spheres, cones and tori there is none, so those pairs count as sharing area and refuse as built. Keep owes the same kind of reading: as built the door chains pairs whose *boxes* overlap (A found this too), so its refusal depends on the frame until the door reads which faces meet.
- *"Left unglued, the pit's floor and the level top end on two records that hold together" (A).* Answered by change 2. The ordinary merge reads that pair, finds one carrier and joins them, which is the base's body. The objection holds only under A's merge, which reads keys alone.
- *"Three approved rules force the refusal" (C).* Stands as logic. It is answered by naming the rule that changes, above.
- *"Dropping a pair drops a Zero verdict" (C).* True, and it is the price. What is dropped is a Zero no face can honour, and only for faces that merely touch.

**Where I still differ.**
- **From A, on the split.** A puts B2 on A1's record, first written, and leaves the exactly coplanar pair (A11, B2) unglued. In A∖B the crease then sits at x = 2 where the base has it at x = 1, and it moves with written order. DESIGN lets order decide "only which description a glued face keeps". C makes the same point against it. No measurement settles this; it is how that sentence is read.
- **From A, on area.** A leaves a pair that shares area on two records and expects a later stage to refuse it. The base's own behaviour says otherwise: it built the wider tool with (A1, B2) unglued and sharing area. *Measurement:* the wider tool's union on the base. Read which stage decides the part of A1 under the tool, and on what margin. If that margin is below ε, leaving such pairs to later stages is unsafe and the door must refuse them.
- **From A, on the merge.** A's merge reads keys only and lets the finish gate refuse. DESIGN says "every door that can leave a pair the merge would glue ends with a reported merge". C and I agree here. *Measurement:* two long bars crossing at right angles, each top leaning 1ε per unit along its own length, intersected, on the built tree. Read whether it ends at `OutputRunOnRecords`.
- **From C's Keep.** The fact is that A∪B, whose result is A unchanged, refuses over a face the result does not hold. Whether that is acceptable is your call. *Measurement on the frame:* the walled body with the tool 0.2 short of A1, united axis-aligned and again with both solids turned 45° about z. If the second refuses `NoRecordHolds` and the first builds, Keep as built is not one state either.
- **From C's Defer.** Defer glues the pairs of an unheld set while their faces stay on two records. Then "glued" means two things, and B2 is read as one surface with A1 and with A11, which nobody read as one. That is the composition PR 7926 removed. I leave such pairs unglued. *Measurement:* three flush blocks meeting at one corner, one top leaning so that no record holds the three, united in all six orders. Read whether any order refuses, under Defer and under mine.

**Outcomes.**

| Body | As built | Recommended |
|---|---|---|
| Walled, A∪B, A∩B, B∪A, B∩A | refuse | build as the base (measured with these two pairs unheld) |
| Walled, B∖A | refuses | empty (measured) |
| Walled, A∖B | refuses | the base's 7 faces: floor joined to A11, A1 its own face (not run) |
| Walled, tool wider than the wall | refuses | refuses; the base built it |
| Two slabs and a block | refuses | refuses; the base refused too |

- A∖B has one open point under every answer that builds it, A's and Defer included. Its result has an edge between the leaning and the level record, whose planes cross a full unit from that edge. *Measurement:* on the base's A∖B result, read the description stored on the edge between A1 and the floor.
- Newly refuses against the tree as built: nothing at the door (sure). An unheld chain left as two surfaces may refuse at a later stage where the built door refused first.

**Text that changes.**
- `[topo.one-record.boolean]`: "…a set no record holds refuses the operation." becomes:
  > The pairs a record holds chain into sets of faces, and the door picks each set's kept record by the same rule. A chain no record holds is not one surface. Its pairs whose faces only touch, along an edge or at a point, are not glued: their faces keep their records and are two surfaces to every later stage. Its pairs whose faces share area chain again, and such a set no record holds refuses the operation. Two faces only touch where a reading in the chart of a record that holds the pair certifies their interiors apart; a pair with no such certificate shares area.
- C4, "An operation glues a cross-operand face pair at its glue door where a record of the pair holds it", becomes "…where a record holds the pair's set". This is rule 1's change.
- `[topo.one-record.merge]`, the output-merge sentence (this unit's text; its refusal was never put to you), becomes:
  > The Boolean's output merge is this merge. Its glue door left each set on one record, so a set's pieces reach it on one key; a run its margins decide one carrier across records is read on the result's faces, which the door never read, and is the act followed by the surgery like any other.
- `.token`, `.kept`, `.act`, `.rest` and DESIGN's text are unchanged.

**Confidence.**
- Recommendation: likely.
- Unheld chains left unjoined rather than split by written order: likely, no longer close.
- Refusing an area-sharing set at the door rather than later: likely; the wider-tool measurement would make it sure or overturn it.
- The output merge as the ordinary merge: likely.
- The door refuses only what the built rule already refuses: sure.

## For the orchestrator

**What moved, exactly.**
- Corrected: my first report's claim that the remaining refusals were all bodies the base also refused. The "or wider" poses among the 33 are not. I have not seen how the 33 divide by pose; C asks for the same breakdown.
- Added: C4 as changed text (rule 1). My first report said only the two `[topo.one-record]` sentences changed.
- Firmer against the written-order variant, on C's point that it unglues the exact pair and keeps the tilted one.
- Unchanged: the recommendation itself and change 2.

**Agreements worth using.**
- A, C and I all want `OutputRunOnRecords` gone. A replaces it with the gate's refusal; C and I with the ordinary merge.
- A and I both found the box-overlap chaining by reading. C did not raise it. It weighs on Keep and wants its own row whatever is chosen.
- A and I both noticed the A∖B edge between two near-parallel records. It decides A∖B under every answer but Keep.

**Claims I could not check.**
- That the base built the wider tool through a classification below ε. This is inferred from the brief: the base did not glue (A1, B2), and the wider poses are among those that crossed from built.
- That `planes_continue` over the pair's extent is unchanged between the base and the head. C says so; the diff of `merge_faces.rs` is small and I did not see it touch that reading. A∖B "as the base" rests on it.
- A's `undecided: true` explanation (each datum read at the face's own centre) matches what I read in `zero_against`. Nobody ran it.

**The five measurements, in the order I would run them.**
1. The 33 results by pose: flush tool against wider tool.
2. The wider tool's union on the base: which stage classifies A1's region under B2, and on what margin.
3. The base's A∖B: the description stored on the edge between A1 and the floor.
4. The frame probe on the head: the tool 0.2 short of A1, axis-aligned and turned 45° about z.
5. Crossing bars intersected on the head: whether it reaches `OutputRunOnRecords`.

**If Ev takes Keep**, the frame probe and the `NoRecordHolds` recourse (A1 and A11 never meet, and the message tells the user to move them) still want rows.

**Stage 2.** The n-ary door forms sets the same way, so DM4's set sentence changes with whichever answer is taken.
