You are designer B in this round; the others are A and C.

(EMBED orchestrator) **Closing round, design-routed-crossing.** All three first reports recommend the same final state:
- the certificate gains a conviction, a crossing shown by a change of side;
- it reads two distances past the band with their signs, and nothing in the band;
- no stop on a depth or a count;
- the pair budget stays as the backstop for what no reading decides;
- "Between cells of the two faces themselves a distance only clears" stays as written.

I assembled one text from the three. The two other reports are attached below verbatim, so you can see where each phrase came from. Please do four things:
1. **Sign or amend the text**, sentence by sentence. Send an amendment only where a sentence is wrong or loses something your report needs, not for style.
2. **Choice 1 (scope).** Does the reading apply (a) to pairs of cells of two faces that share an edge only, or (b) to every pair of cells that share nothing? (b) includes faces that share only a vertex, and a face against itself, which distance still convicts today. Which, and why. If (b), does distance's conviction then go for those pairs?
3. **Choice 2 (the witness).** Should `Crossing` say which evidence it carries (a separation decided within ε between pieces that do not meet, or a change of side)? Is that a sentence in the clause, or only in the unit?
4. **Anything the PR to Ev must say** that the text below leaves out: a case left refused, a cost, a consequence for E7.

**The draft**, to stand in `[topology.tiers]` after the paragraph "A certified pair of cells …" and its two kinds:

> **A pair of cells shown to cross.** The proof can also show that two cells of faces that meet cross. One cell holds two points decided more than the band from the other face's surface, on opposite sides of it, joined by a path in the cell along which that surface is crossed at a point decided inside both faces' trims, a point the two cells do not share. Each reading is a distance decided past the band, with its sign; nothing inside the band is read, and no length or count decides it. The body is told that it crosses, with that point. A pair neither certified nor shown to cross is split. Where neither ever resolves (a touch from one side, or a crossing no deeper than the band), the walk's budget refuses it.

Reply with `send_message` to `session_018u3gVFQSECnnYvnvggrF2a`: SIGNED or AMENDED (with the sentence and your replacement), your answers to choices 1 and 2, and item 4. At most 40 lines. Do not prototype further.


---
## Designer A's first report (verbatim)

(EMBED designer, design-routed-crossing) Report below.

## For Ev

**Recommendation (likely): give the certificate a conviction that reads sides, not distance, and add no stop.** Between two faces A and B that share an edge, take a pair of cells, each decided inside its own face's interior. Suppose B's cell holds one point decided more than the band above A's surface and another decided more than the band below it, joined by a path in B's cell that stays over A's cell. Then B passes from one side of A to the other, so (intermediate value theorem) it meets A at a point interior to both faces. Two faces' interiors meeting is a crossing: the body is told `Crosses`, with that point as the witness. The pair budget stays as the backstop it already is. It is not a stop for this case.

**What is wrong with the question as asked (sure).** The three measured stops differ only in when they give up, and no depth separates a pair the certificate certifies late (PR 9056's `A ∖ B`) from a crossing, because depth is not what tells them apart. What does is whether B is on both sides of A. The routed path can prove that two cells only meet where they share something. It cannot prove that they meet anywhere else. Main's conviction was a coincidence reading (two sample points decided within ε). Beside a shared edge, every pair of points is within ε, so that reading cannot tell a crossing from the edge itself. The unit rightly removed it and put nothing in its place. A crossing is not a small distance. It is a change of side, and that is what to read.

**Why this keeps every ratified rule (likely).** Each of the two readings is a *clear*: a signed distance decided past the band, i.e. what `[topology.tiers]` already lets distance do between cells of meeting faces ("a distance only clears"). Nothing inside the band is read, so a parting in the band is never taken for a meeting. The conviction comes from connectedness, not from any length. It reads no zone or extent (your PR 4335 ruling), no length gates it, and no count or depth decides it: the walk reaches it at the depth the shape needs. It is a proof, so it cannot fire on a valid body.

**Measured** with a throwaway prototype on `embed/wedge-clears`, not committed. It uses f64 points, not enclosures. A's side is read along A's normal at the foot point, with the foot inside A's cell. Settings: default ε, opt 1, 4-core box.

| row | head (budget, no witness) | with the reading |
|---|---|---|
| fast-set `a_face_through_its_neighbours_inside_is_refused` | 26 s | **0.02 s**, 141 splits |
| face-through grid (27 settings) | 759 s | **2.6 s**, all 27 convicted at pair depth 19–35 |
| dip grid (24) | 653 s | 166 s: 21 convicted; the shallowest (B only 50ε under A over 1 mm) need pair depth 45–50 |
| mitre (two cylinders) | 707 s | **0.6 s**, 158 splits |
| carvetail fold | 9.2 s | **0.09 s**, 2 splits |
| seam cylinder | 347 s | **0.10 s**, 39 splits |
| tipped base (first pose) | 644 s | **1.9 s**, 1,433 splits |

Valid bodies: none was convicted. PR 9056's body is `Embedded` in 0.7 s, and the control tongue passes, as do the clear tongue and the far-corner guard. The flat cone (valid, refused at the budget today) was not convicted, and neither was any far-corner grid setting (valid, or refused in the band). **But the prototype's own cost is real:** the flat cone went from 86 s to over 900 s (cut off), and the far-corner grid from 567 s to over 1,700 s (cut off). The prototype finds each point's foot on A by iteration, at 25 points per pair, on every routed pair whose cells are inside both faces, and the flat cone walks about 65,000 such pairs. A build would read A's side in closed form, since every analytic carrier has an implicit equation the certificate already uses, and only where B's cell is not already on one side of A. That should make the reading a few evaluations per pair, but this is unmeasured (likely).

**The answers, as final states.**

- **A (recommended): the crossing reading above, budget as backstop.**
  - It makes true:
    - a transversal crossing between meeting faces is told `Crosses`, with a point, about as fast as main;
    - no valid body changes verdict;
    - the routed path decides both ways.
  - It leaves open:
    - **A touch with no crossing.** A face curling back onto its neighbour from one side (a one-sided contact) shows no change of side. It is still refused only at the budget. You accepted it being refused on PR 7994 (never accepted either way); the remaining cost is the walk. (Sure.)
    - **Free-form carriers.** A on a NURBS carrier has no implicit side function. The reading needs A's part of the cell presented as a graph over a plane (the certificate already presents cells that way). Until then such pairs walk to the budget as today. (Likely.)
  - It changes text:
    - `[topology.tiers]` gains a paragraph, *A crossing between faces that meet*: shown by a change of side, each side decided past the band, on cells inside both faces;
    - E7's "a violation, with a witness, unless its faces share an edge: that pair is refused" becomes "…where faces sharing an edge cross, the witness is a change of side; what neither reading decides is refused";
    - `Embedding::Crosses`'s doc changes to match.

    This is a new design clause, so it waits for your sign-off. It does not contradict "Between cells of the two faces themselves a distance only clears", which stays as written.
  - Reversible: it is one more outcome of the certificate.
- **B: a stop keyed on something other than depth.** For example, the arm and shared cell of the last split, or the separator's margin stalling (the open question on the filed row). Each is a guess at "will this certify later", with nothing proving that it separates the two populations. The same 9056-against-crossing collision can recur at any key. It also still gives no witness. Rejected.
- **C: distance convicts again, outside a marked zone about the shared edge.** This is the alternative you declined on PR 7994: it reads the extent your PR 4335 ruling says nothing should read. Rejected.
- **D: keep the head.** Every crossing walks to 65,536 pairs, the slow set gains about 75 min, and the user is told a budget ran out on two faces "touching through" their shared edge, which points away from where they actually cross. Rules met, but the answer is useless. Rejected.

**What the user sees under A.** "Face B passes through face A at (x, y, z)", the same `Crosses` as for faces that share nothing. The witness's meaning changes. Today `Crossing.distance` is a separation decided within ε. Here it is a point bracketed on B where B changes side of A. So `Crossing` should say which evidence it carries, rather than putting a meaningless distance in that field. (Likely.)

**Confidence:**
- the soundness argument: sure;
- that it ends the measured crossing rows: sure for the prototype; likely for the certified version, which reads enclosures and so may need a little more depth;
- the free-form gap: likely;
- no change to valid verdicts: sure by construction, and measured on the rows above.

## For the orchestrator

- **Brief errata.**
  - `origin/embed/wedge-clears` is at `b5cfbedd5a`, not `b014f389d8`; the one extra commit only adds the cost table to the routed-pair row.
  - Of Ev's comments on 7994, 8452, 7319 and 8533, the one that bears on this is 7994 ("sounds good" to "between meeting faces distance only clears; the rest is the angle reading's", accepting that a face curling back to touch is refused rather than witnessed). The others are about the band's meaning, the nearest point, and "refused eventually is fine".
  - All "(EMBED orchestrator)" comments are posted from the same account. I read only the ones without that prefix as Ev's.
- **Prototype.**
  - Where it lived: a scratch worktree (since removed), `clearance.rs` in `Bound::pair`'s routed `Split` branch, behind `PROTO_CROSS`; nothing was pushed. Some runs shared the 4 cores with one other run.
  - The gate: both cells are `CellRegion::Inside`, and a 5×5 grid of B stations is read against A through a Gauss–Newton foot point in A's cell, with the side along A's normal past `band.escalate_width()`. It then bisects the B chart segment, keeping every foot inside A's cell.
  - It returns a marker refusal `Uncertified{…, ByKind}`, so the pinned rows "fail" only their pin (`Departure`).
  - The tipped base stopped at its first pose for that reason. Its other poses were not run.
  - Not run: the cone graze row; at_interval scalars except the clear tongue; ε 1e-6 and 1e-12.
- **What a build has to do that the prototype skipped.**
  - Certify the column: B's path enclosure must lie over A's presented rectangle, read through `Psi::Implicit` for analytic carriers, or a plane plus the cell's deviation.
  - Exclude cells that hold a recorded contact.
  - Fire only on routed pairs.
  - The witness then becomes a bracketed point.
- **Dip grid at 166 s.** My unmeasured guess is that most of it is the level-synchronous walk, which splits every routed pair near the shared edge on every level until the shallow settings resolve. That cost exists without this reading (`a-routed-pairs-cell-is-presented-against-its-shared-edges-afresh-at-every-pair`, P4). Three dip settings did not fire, and I did not trace why; they still refuse.
- **Filed rows this would close or reshape.**
  - `a-crossing-between-faces-that-share-an-edge-is-refused-without-a-witness`: its own guess, a certified change of side, is this design.
  - `a-routed-pair-…-walks-to-the-pair-budget`: closed for transversal crossings; touches and free-form carriers remain.
  - `no-row-has-a-crossing-close-inside-both-faces-…`: this reading needs no boundary, so the wanted curved row becomes a positive test for it.
- **Off-question.** The refusal text "touch through {edge}, and the departure certificate did not discharge them" names the shared edge for a crossing that lies elsewhere. Under A that case stops being refused, but the text stays misleading for the remaining budget refusals of touches.

---
## Designer C's first report (verbatim)

(EMBED designer lane, design-routed-crossing) Report below.

## For Ev

**Recommendation (likely): give the routed reading a way to convict, read by sides and not by distance. Then a real crossing between faces that share an edge ends its walk at a witness, at a depth set by the crossing's own geometry. No stop of any kind is needed for those pairs.** The pair budget stays the backstop it already is, and the only crossings it still meets are ones shallower than the band.

**The premise, corrected (sure).** The question as put was "what stop ends the walk of a routed pair". That is the wrong thing to want. Between two faces that share an edge, a pair of cells that distance does not clear goes to the certificate (the "routed" pair). The certificate's outcomes are certified, split, refused and cusp: it can prove that two cells do not meet, and it has no way to prove that they do. On a body whose faces really cross, nothing on that path can ever say so. So whatever ends the walk ends it as a count. A depth stop is a count, and so is the pair budget. Each measured stop fails in a different way because each one is a count standing in for a decision that does not exist yet. No depth separated PR 9056's valid body from the crossings, and none can. The defect is the missing outcome, not the choice of stop.

**What two faces that share an edge look like when they cross (likely).** Two carriers that share an edge meet along a curve that holds the edge. A crossing is usually that curve continued past a shared vertex, lying inside both faces. Examples are the mitre folded back past its ellipse, the tipped base past a rim vertex, and the tongues past the line of their edge. Every routed crossing row refuses at a cell that holds the shared edge or vertex, which fits this. Near the vertex the faces cross transversally. At a distance r from it, each face lies about r·sin φ to either side of the other, so a few cells' depth already puts the crossing well past the band.

### The answers, as final states

**A. A crossing shown by sides (recommended).** The certificate gains a fifth outcome, `Crosses { witness }`. Its reading uses no distance between the two cells.
- It reads two points of one face's cell, b₁ and b₂, each decided **more than the band** from the other face's carrier, on **opposite sides** of it. That is a sign, plus a distance decided past the band: the two kinds of reading PR 8533 allows.
- The zero set of the carrier function between them, along the cell, is decided **inside both faces' trims**, by the same point-in-face reading the walk already uses.
- So the boundary passes through the other face, by more than the band on each side. That is a crossing at every reading of the tolerance.
- The witness is the crossing point, named with its two faces, and the user is told `Crosses` with that witness, as main tells them today.

What it makes true:
- *No body main certifies is refused or convicted* (sure). The outcome fires only on a crossing that is real in the stored data, by more than the band. Any certified body has none.
- *No crossing past the band is told `Embedded`*: nothing about that changes (sure).
- *No count decides the crossing* (likely). The walk ends at its first finding, at the level where the crossing first resolves past the band. That level is set by the crossing's angle and position, not by a dial.
- *Cost on the crossing rows:* about main's (likely, not measured). Main's distance witness had to find two points within ε of each other. This one only needs a crossing deeper than the band, which resolves at coarser cells.
- *Cost on valid bodies:* one sign-and-station reading at each routed split. It never fires on them. The extra time is not measured.

Why it is safe beside the shared edge (likely):
- The certificate already concedes a crossing within ε beside what the cells share: an ε-off edge can leave the carriers crossing in a strip near it.
- At a shallow angle θ, that strip can reach about ε/sin θ from the edge, far past the band. But its depth stays within about ε.
- Requiring both sides past K·ε is exactly what keeps the outcome out of that strip.
- For the same reason **there is no matching "refuse in the band" reading**. A wrong side decided by less than the band, off the shared edge, also happens on a valid shallow curved wedge.

What it leaves possible:
- A crossing whose depth stays inside the band on one side everywhere still walks to the pair budget and is refused, with no witness. That is the band doing its job: nothing is decided there. The cost it pays is the budget's.
- On a free-form carrier the "carrier function" is local (a separator the proof chooses, with its gradient bounded). Whether every crossing shape on free-form faces resolves is **unsure**. Analytic carriers are fine.

It is reversible: it is one outcome and one reading. Removing it puts the walk back exactly where the branch is now.

Worked example: the fast-set tongue (`t = 0.5`, `y₀ = 0.2`, `xt = 2.5`).
- B passes down through A along the line of their edge, metres past its end.
- A cell of B about a decimetre across that straddles that line has points about 0.1·sin(angle) m on either side of A's plane, which is millions of bands.
- The line's points in that cell are decided inside A and inside B.
- So it is `Crosses` within a few levels, where the head walks 26 s to 65,536 pairs.

**B. Build only the readings you already ratified on PR 8452** (a boundary part's distance to the other face, and the rest of an edge past where it leaves the band), and add no cell outcome.
- These run on whole faces, before the walk, and convict with a witness wherever a crossing curve ends on a boundary part of either face that lies off the shared edge. A part decided within ε of the other face is a coincidence between pieces that do not meet.
- They are owed anyway: the unit is dispatched, and nothing on main or the branch has them yet.
- But a crossing whose curve ends only at shared vertices, or closes inside both faces, has no boundary part to read. Such a crossing still walks to the budget. That is likely the tipped base and the mitre (the continued curve runs between shared vertices; unsure, not traced), and certainly the curved "bulge" body filed as P3.
- So B is a subset of the cases A covers, read earlier and more cheaply. It is not a replacement. **I would build both:** B because it is ratified, and A for the rest.

**C. Keep the branch as it is** (the per-cell floor, crossings refused at the budget). Every rule of the program holds except the third: the budget, a count chosen ahead, decides every routed crossing. It also costs the measured 26 s to 780 s per row and about an hour and a quarter on the slow set. Rejected.

**D. A stop at a routed pair depth.** Measured from 40 to 80, no depth separated 9056's valid `A ∖ B` from the crossings. It also breaks the third rule by construction. Rejected (sure).

**E. A zone about the shared edge, with distance convicting outside it.** You declined this on PR 7994, and PR 4335 says that extent is a level set nothing reads. A is not a zone: it reads no extent. Rejected.

### Ratified text this changes

- `[topology.tiers]`, "Between cells of the two faces themselves a distance only clears." Its source is PR 8452's decision 2, which you approved. A keeps the sentence and adds one beside it:
  > "A crossing between them is shown by sides: a cell of one face decided more than the band to both sides of the other's carrier, where the carrier crosses it inside both faces."
- The certificate paragraph ("A certified pair of cells is proved to meet only on what the cells share") gains the dual: a pair is convicted only by that reading.
- `docs/ERROR-DESIGN.md` E7, on PR 8359's branch: "…unless its faces share an edge: that pair is refused". This is agent text on an unmerged branch; you have not commented on 8359. It would become "…a violation with a witness, shown by sides where its faces share an edge; refused where no side resolves".

**What you are asked:** may the routed reading convict by sides, as above? Yes is the recommendation. **Confidence:** recommendation *likely*. The premise (no stop can be right; an outcome is missing) *sure*. A's soundness on analytic carriers *likely*, on free-form *unsure*. A's cost *not measured*.

## For the orchestrator

- **The branch head moved.** `origin/embed/wedge-clears` is `b5cfbedd5a`, one commit past the brief's `b014f389d8` (the cost row's mitre and tongue lines). I read it as found. I ran nothing: the recommendation rests on reading the code, not on a build.
- **The PR 8452 readings are not built anywhere.** The part and rest distances to the other face are absent on main and on the branch (grep: no `part_distance` / `distance_to_face`). Their unit `the-embedding-question-levers-beside-a-shared-cell-at-how-far-the-narrower-face-runs` (#8408) is dispatched, and `the-near-run-part-ask-reads-an-arc-five-thousand-bands-clear-undecided-at-its-cut-budget` (P1) is open on it. Answer B is that unit. Its interaction with this question is worth saying on the `[ev]` PR: it convicts a subset of the routed crossings with a witness, before the walk.
- **Measure before the `[ev]` PR claims A's cost.**
  - Prototype A as an arm read at each routed `Outcome::Split` in `Bound::pair` (`clearance.rs`): b₁, b₂ from the cell's corners and centre; the zero set placed by `RegionMemo::station`.
  - Run it on the four crossing rows plus the mitre, the fast tongue guard, 9056's `the_corners_bodies_read_their_thin_faces_middles_just_under_its_offer`, the drum and lune slow rows (valid-body cost), and the tour walk.
  - Pass means: every crossing row `Crosses` with its witness off the shared cell; 9056 `Embedded`; the tour's verdicts unchanged.
- **"Crossings sit on the shared curve continued past a vertex" is my geometric reading.** It fits "their refusals are reached at cells holding the shared edge" from 8359's mutant table, but I did not trace any fixture's crossing locus. Whether the tipped base's and the mitre's crossings end only at shared vertices (which decides whether B alone catches them) is untraced.
- **Why there is no in-band refusal:**
  - The concession strip of an ε-off shared edge at a shallow angle reaches about ε/sin θ off the edge. A wrong side read there inside the band is a valid body.
  - So only "past the band on both sides" is safe.
  - If the measurement shows crossings that stay inside the band on one side (the cone a millionth past a graze?), they keep the budget refusal. Filed nowhere yet. It is the class of EMBEDCONE's `a-pair-no-halving-can-sign-is-typed-stuck-before-the-pair-budget`.
- **The brief says E7 is "ratified" on the branch.** It is agent text from commit `71a61f8866`, on an open PR with no comment from Ev. The DESIGN sentence comes from PR 8452's decision 2, worded by the orchestrator and approved by Ev ("ok cool, that makes sense too then"). The shallow checkout shows it at a graft, so `-S` could not show the writing commit.
- **The design row `a-crossing-between-faces-that-share-an-edge-is-refused-without-a-witness`** already names "a certified change of side" as its candidate. A is that idea, plus two conditions: both sides past the band, and the zero set inside both trims. Without them it is unsound beside an ε-off edge, as argued above.
- **The P3 row `no-row-has-a-crossing-close-inside-both-faces-of-a-routed-pair`** becomes A's test, not only y1's: a bulge crossing past the band should read `Crosses` under A.
- The mitre measurement you forwarded (707 s, `Budget{Pairs}`) is the same class and is covered by the above. I changed no file in the repository and pushed nothing. One scratch worktree was created and removed.

