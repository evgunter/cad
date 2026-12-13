
## (EMBED designer lane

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
