## For Ev

**My position now (likely). I have moved to B's final state, with one addition.**

1. **Only faces that share area must end on one record.** Where one record holds a whole chain, nothing changes from the rule as built: the same kept record and the same act. Where no record holds the chain, each pair in it is asked one more question: do the two faces share area?
   - A pair that only touches (along an edge or at a point) is not one carrier. Its faces keep their records, nothing moves on that link, and every later stage sees two surfaces.
   - Pairs that share area chain again. Such a set refuses the operation only if no record holds it, the same in every member order.
   - "Only touches" needs a certificate that the two faces' interiors are apart. The certificate is read in the chart of a record that holds the pair. A pair without one counts as sharing area. Sphere, cone and torus pairs have no such reading yet, so they behave exactly as built.
2. **The Boolean's output merge is the ordinary merge.** Two result faces that its reading finds one carrier across records are put on one record by your rule and merged. `OutputRunOnRecords` goes. The merge's only remaining refusal, `RunUnheld`, applies to runs the current code already refuses, so this makes no body newly refuse (sure).
3. **Addition: a pair needs its faces to meet before it can chain.** The door forms candidate pairs from overlapping bounding boxes (`decided_glue` takes `overlapping_pairs`). Two faces whose boxes overlap need not touch, so which pairs chain depends on the frame. A pair should be held only where its faces meet, at a point, an edge or an area. Change 1 removes the frame-dependent *refusals*; this fix removes the frame-dependent *moves*. (Confidence: likely, by reading.)

Terms: a *record* is a surface description that faces wear. A record *holds* a face when the face reads Zero against it over that face. A *chain* is pairs linked through a shared face. The *door* is where the Boolean reads its operands before it cuts anything.

**What the faces are.** A1 is the leaning long top, A11 the level long top, B2 the block's bottom between them.

**What this gives:**

| Body | Result | Confidence |
|---|---|---|
| Walled body, A∪B and B∪A (= A) | build | likely |
| Walled body, A∩B and B∩A (= B) | build; B's bottom keeps its own record | likely |
| Walled body, B∖A | empty | likely |
| Walled body, A∖B | 7 faces, as the base built it: the pit's floor merges with A11 on A11's record, and A1 stays its own face (see the measurement below) | likely |
| Two slabs and a block | refuses in every operation and order (block's bottom shares area with both tops; no record holds the three) | likely |

- Newly builds, against the tree as built: any face that only touches two faces no one record holds. The smallest is the walled body.
- Newly refuses at the door: none (sure, by construction). Touching faces left on two records may still refuse at later stages, but only in chains the built door already refuses.

**What moved me, and to what.** My first answer was to keep the refusal and report the class. Two of B's points moved me, and both also reach Defer, the alternative I gave:
- **The refusal answers a question nothing in the operation asks.** In A∪B the result is A itself, and A1 and A11 never meet in it. A single undecided pair refuses only where some stage meets it (`[topo.one-record.boolean]`). A chain refusing at the door is stricter than its own pairs are.
- **The refusal depends on the frame.** The links come from box overlap. B gives the case: the tool 0.2 short of A1 has no (A1, B2) pair when axis-aligned, but turned 45° about z the boxes overlap and the body would refuse. I did not know this.

**B's answer also removes my reason for preferring Keep over Defer.** Defer left glued pairs on two records inside the operation, which PR 8220 removed. B's touching pairs are not glued at all, so nothing inside the operation reads a glued pair across two records. A corner where two faces' sectors only touch records nothing (C4), which is how the base's unglued (A1, B2) pair built.

**Each objection to my first answer:**
- **"The chain composes two verdicts about two different records,"** against `[topo.one-record.token]`. Partly stands. The refusal mints no token, so the clause's letter is kept. But to refuse, the set rule has to read A11 against A1's record, a reading no stage of the operation needs. That is the composition the clause exists to stop. Conceded.
- **"The door refuses a pair no stage meets."** Stands. I listed it myself as Keep's cost, and it is decisive.
- **"The links come from box overlap, so the refusal depends on the frame."** Stands against my first answer. It also stands, for *moves*, against A's and B's answers. Hence my addition 3.
- **"B's reading needs no area-only door for the bodies that build today."** Answered in B's favour. My objection (no area reading for `CarrierTilt` pairs or curved pairs) assumed the area test applied to every pair. B applies it only to chains no record holds, and a pair with no certificate counts as sharing area. So a held chain is untouched and curved pairs behave as built. It does need a new reading: B names the at-rest `census::planar_interiors_meet`. That function reads two faces of one body, so it needs adapting to two operands in a holding record's chart. Unbuilt either way.

**Where I still differ from A, and what decides it.**
- **Splitting by written order.** A splits an unheld chain into parts, first record in written order first. That puts B2 on A1's record, and in A∖B the crease moves from x = 1 to x = 2. So written order decides where the result's faces divide, not only which description a face keeps. DESIGN says "the written order decides only which description a glued face keeps and which fold step a refusal names". That text decides it against the split, unless Ev chooses to widen it. No measurement settles this; it is a reading.
- **The output merge.** A's merge reads keys only and leaves the finish gate to judge. The gate refuses a run it reads one face (`MergeableFacesAtRest`), where the ordinary merge would join that run into a valid body. A mergeable pair on two records then refuses where it could build. A body that reaches this decides it. B names one, unverified: two long bars crossing at right angles, each top leaning 1ε per unit along its own length, intersected.
  - *Measurement:* on the tree, does that A∩B end with `OutputRunOnRecords`, or refuse earlier?

**Where I still differ from B.** Only in addition 3. B files the frame-dependent moves as a separate defect. I would land the "faces meet" test with this answer, because without it the new area test is asked of pairs that don't touch at all.
- *Measurement:* B's turned body (tool 0.2 short of A1, rotated 45° about z). On the head, does `decided_glue` hold (A1, B2)?

**One measurement settles A∖B for all three answers.** Read whether the leaning top A1 and the pit's floor are one plane over both faces (`planes_continue` over the pair's extent) on the base's A∖B result. That is the same reading the at-rest maximal-faces check uses.
- If it reads definitely apart, A∖B builds as the base did.
- If it reads undecided, A∖B refuses `MergeUndecidedAtRest` with the ε lever under every answer. A expects this, from its reading of where the face's datum sits.

**Text** (B's wordings, which I adopt):
- `[topo.one-record.boolean]`. Now: "The pairs a record holds chain into sets of faces, and the door picks each set's kept record by the same rule; a set no record holds refuses the operation." Becomes: "The pairs a record holds, of faces that meet, chain into sets of faces, and the door picks each set's kept record by the same rule. A chain no record holds is not one surface. Its pairs whose faces only touch, along an edge or at a point, are not one carrier: their faces keep their records and are two surfaces to every later stage. Its pairs whose faces share area chain again, and such a set no record holds refuses the operation. Two faces only touch where a reading in the chart of a record that holds the pair certifies their interiors apart; a pair with no such certificate shares area."
- `[topo.one-record.merge]`. The output-merge sentence becomes: "The Boolean's output merge is this merge. Its glue door left each set on one record, so a set's pieces reach it on one key; a run its margins decide one carrier across records is read on the result's faces, which the door never read, and is the act followed by the surgery like any other."
- `[topo.one-record.kept]`'s "where no record holds the act refuses" stands: a set is now only what must be one record.
- **Provenance:** the chain refusal came in agent text that Ev approved as a whole (PRs 7926 and 8220). Ev was never shown a chain no record holds. The output-merge refusal was never put to Ev.

**Confidence.** The recommendation: likely. "Makes no body newly refuse at the door": sure. A∖B's outcome: unsure until the measurement above.

## For the orchestrator

- **Inputs:** read A's and B's first reports in full, DESIGN's line on written order ([operations.operators] neighbourhood), and the doc of `census::planar_interiors_meet` (a one-body at-rest reading, polygon faces only). Nothing run.
- **Remaining disagreement among the three:**
  - With A, it is a reading of DESIGN's "written order decides only which description" plus one measurement (B's crossing bars).
  - With B, it is only whether the "faces meet" test lands now or is filed.
  - All three agree that `OutputRunOnRecords` should go in its current form. A differs on what replaces it.
- **Measurements worth running before Ev is asked, in priority order:**
  1. `planes_continue(A1, floor)` on the base's A∖B result. It decides A∖B under every answer.
  2. `zero_against(A11, 7v1)`: definite or undecided, and why. A's datum hypothesis.
  3. B's turned body on the head. Confirms the frame dependence.
  4. B's crossing bars A∩B on the head.
  5. Under B's state, the walled body and the three flush slabs with one top leaning, in all member orders. This checks for order dependence, since touching pairs left unglued reach corners.
- **Off-question defects, to be filed by whoever files (both are in A's and B's reports; I add nothing new):**
  - Box-overlap chaining in `glue.rs` `decided_glue`.
  - The `NoRecordHolds` recourse text.
  - `OutputRunOnRecords` carrying a kernel-defect ending.
  - The stale module docs in `merge_faces.rs` and `boolean/ops.rs`.
