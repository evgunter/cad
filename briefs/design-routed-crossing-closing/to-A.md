You are designer A in this round; the others are B and C.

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
## Designer B's first report (verbatim)

(designer report: design-routed-crossing; measured on `origin/embed/wedge-clears` as found, `b5cfbedd5a`, one commit past the brief's `b014f389d8`, a row-text commit only)

## For Ev

**Recommendation (likely): let the embedding question say `Crosses` between two faces that share an edge when it has shown one face passing through the other, by a *change of side*. Add no stop keyed on a depth or a count. One yes/no: may `[topology.tiers]` gain the sentence below.**

Terms. ε is the tolerance (1e-9 m); *the band* is ε to 10ε. The *embedding question* asks whether a body's boundary meets itself. It cuts each pair of faces into pairs of *cells* (chart rectangles). A *certificate* proves a pair of cells meets only on what the cells share. A *routed pair* is a pair of cells of two faces that share an edge which no distance clears; since PR 7994 it is the certificate's alone.

**What is missing (premise check, sure).** The certificate can prove "these two cells do not meet", and has no way to prove "they do". Its answer "split" means "a smaller pair may certify", which is false for every pair holding a real crossing. A reading with one positive finding can only end at a resource bound, so every stop proposed so far (pair depth 40, 80, the pair budget) is a guess at "never", and the measurements show no depth separates a crossing from a valid body that certifies late. The question "which stop" has no good answer; the thing to add is the second finding.

**The finding: a change of side.** Two cells that share nothing are shown to cross when a connected piece of one face stands more than the band off the other face's surface on *both* sides of it, over a part of that face decided inside its trim. By the intermediate value theorem the piece meets the other face there, at a point the two cells do not share, so the boundary is not embedded. Proposed sentence for `[topology.tiers]`, after "A side, and the order it is read at":

> **A change of side.** A pair of cells that share nothing is shown to cross where a connected piece of one stands more than the band from the other face's surface on both of its sides, over a part of that face decided inside its trim. Both readings are distances past the band, with their signs; no separation inside the band is read. That is a crossing, told with its point. A pair neither certified nor shown to cross is split.

Why it does not undo PR 7994 (sure). Your rule there is that between two faces that meet, a distance only clears: a separation inside the band is never read as a coincidence, because two faces legitimately part inside the band beside their edge. A change of side reads no separation inside the band. It reads two distances *past* the band and their signs, which are the two kinds of reading you approved for the certificate on PR 8533. A valid wedge, however shallow, never puts one face past the band on the far side of the other, and the up-to-2ε crossing the certificate concedes beside a shared edge is under the band, so neither can be convicted. It is not the zone you declined on PR 7994 either: nothing reads how far the faces stay within the band.

**What the user is told.** `Crosses`, naming the two faces and the point where one passes through the other, as main told them, in place of "could not decide these two faces" after 65,536 pairs. The witness should say how it was shown (a coincidence within ε between pieces that do not meet, or a passage between faces that share an edge), so that `Crosses` does not mean two things silently.

**Measured** (a prototype on the branch: at each routed pair the certificate would split, look for a common point and read the two sides; `f64`, so a measurement and not yet the enclosure the unit would build; gate build profile, default ε):

| body (crossing) | main | branch head | with the side change |
|---|---|---|---|
| face through its neighbour's inside (fast row) | `Crosses`, 0.2 s | budget, 26.5 s | 7 splits, 0.03 s |
| face-through grid, every setting and pose | 9 s | 759 s | 0.27 s |
| dip through a neighbour, 24 settings | 12 s | 653 s | 0.26 s |
| pipe mitre folded back through its wall (cylinder × plane) | 0.8 s | 707 s | 65 splits, 0.5 s |
| base tipped through a cone's wall (−0.05 tip) | 8.6 s | 644 s | 454 splits, 1.6 s |
| cylinder pierced by a flap on its edge | 0.03 s | 347 s | 6 splits, 0.04 s |
| carvetail loft fold | 0.05 s | 9.2 s | 2 splits, 0.1 s |

Valid bodies, none convicted: the block corner with a thin tool face that a depth stop refused (`Embedded`, 1.0 s); the two-band sliver wedge (`Embedded` in every pose); the clear tongue; the flat cone on its base and the control tongue, both of which main wrongly told `Crosses` (still refused for their own filed reasons, never convicted).

**What it leaves, and what ends those (three kinds; say if any should be handled differently).**
1. *A face's edge or corner within the band of the neighbour, with no passage* (a far corner 0.5ε or 9ε over the other face). Not a crossing, so no finding of this kind applies; measured, it still walks to the budget (772 s). Your PR 8452 ruling already ends it by name: a boundary part that does not meet the shared edge is asked its distance to the other face, ahead of the walk, and refuses "naming the part, the face and the gap". That reading is not built on this branch. It also catches, by name, every crossing that reaches an edge of either face, which between planes is all of them.
2. *A dip or touch shallower than the band, closed inside both faces.* Under the tolerance nothing can tell it from a parting; it is refused at the pair budget, as main refuses its like today. No body we have is one (filed row; curved faces only).
3. *A valid body the certificate cannot yet certify* (the control tongue). A wrong refusal with its own filed row; a stop would only make it quicker, not right.

**Alternatives.**
- *No conviction; build only the PR 8452 distances.* Fewer new words in the clause. A crossing is then a named refusal where it reaches an edge, and a 65,536-pair walk where it closes inside both faces; no point is shown. Defensible; I lean against because the proof of the crossing is available and cheap, and a refusal that names the shared edge for a crossing metres from it misleads.
- *A stop at a depth or count.* Rejected: measured, none separates the two populations, and it lets a number chosen beforehand pick the verdict.
- *A zone about the shared edge with distance asked outside it.* You declined it on PR 7994; unchanged.

**Consequences if yes.** E7 in `docs/ERROR-DESIGN.md` on the branch says a pair of faces sharing an edge at distance 0 "is refused"; it would say such a crossing is shown by a change of side and otherwise refused. That text is the unit's own, not yet merged. Which rejection a failing body is told may again vary with pose (your PR 7319 answer covers it). Reversible: removing the finding returns exactly today's branch.

Confidence: the soundness argument, sure; that it ends every crossing row we have, sure as measured, likely as an enclosure; that kind 1 is the PR 8452 reading's and not this one's, sure (measured); cost on valid bodies, likely small (a search at routed pairs only), measured on few rows.

## For the orchestrator

**Premise corrections.**
- Of the brief's "tongue grid rows 1–13 s → 100–780 s", two are not crossings: `the_control_tongue_is_never_told_it_crosses` is a valid body, and `a_far_corner_back_within_the_band_…` is band proximity. No crossing finding can end them (measured: 134 s and 772 s with the probe on). The far-corner class belongs to the PR 8452 part ask, which is on neither main nor this branch (`part_distance` greps empty in both; it lives on `embed/near-run`, with its own P1 row `the-near-run-part-ask-reads-an-arc-…`).
- "Walks to the pair budget" is not special to routed pairs: it is main's class since PR 8930 (EMBEDCONE's `a-pair-no-halving-can-sign-is-typed-stuck-before-the-pair-budget`). Same root: `Outcome::Split` says "a smaller pair may" with no way to say "cannot". Side change is the "cannot" for crossings; typed-stuck is the one for touches at a shared cell. They should be designed as the same enum growing, not two patches.
- The carvetail fold is a transversal crossing off the seam (probe: sin 0.33, sides ±2e-8 at world (1.0076, 0, 0.5)), not only a wedge inversion at the seam as its doc reads.

**The prototype** (scratch only, nothing pushed; `clearance.rs`, in `Bound::pair` before `match outcome`, env `PROTO_SIDE`): for a routed pair whose outcome is `Split`, `admitted` stations of both cells → `coincidence` (the existing Gauss–Newton) → require gap ≤ ε, both stations `FaceContainment::In`; direction in B's tangent plane leaving A fastest; step out both ways at reaches 2Kε/sin·2ⁿ until the offset from A (read at the foot on A's tangent plane, foot placed `In` A, B's point placed `In` B) passes 2Kε with the right sign. On success it ends the walk (as a `WitnessUnverified` refusal, to see it). Receipts: guard depth 3, 7 splits, 5 probes; dip settings depth 1–11; mitre depth 7; tipped base depth 18; seam cylinder depth 4; carvetail depth 1. With a fixed reach of 100Kε/sin the three dip settings `(5e-5, 1e-2, 1e-3, 2e-2)` were missed (dip about 5 bands deep) and walked to the budget; the reach search fixed them. So the reading must search the reach, and a dip under about 2 bands is kind 2.

**What the unit owes beyond the prototype.**
- An enclosure, not `f64`: existence of a common point of the carriers in a box (interval Newton / Miranda on `S_a(u,v) − S_b(σ(s))`), both chart rectangles decided `CellRegion::Inside`, and the two end offsets decided past the band with opposite signs. Home: `injective`, as `Outcome::Crosses`, so the walk does not go through the distance verifier (`ask.confirms` is the distance table).
- `Crossing` needs the kind of showing; its `distance` field is not the fact for a passage (the two reaches are).
- Rows: a valid body with a station within ε of a neighbour off the shared edge and no passage must not convict (the control tongue and flat cone are those; pin "never `Crosses`" on both, as now). Mutants: sides read without the trim placement (should convict a face passing the other's surface outside its trim); one side only; reach under the band.
- Where to probe is cost only (I probed every routed `Split`; control tongue 134 s against 101 s at head, 65k probes). Probing subtree roots as the exhibit arm does is enough on every row above (all found by depth 18).

**Not measured.** The tipped base's −0.01 tip (the row's pin panics after −0.05); the graze cone row (I do not know whether its 10⁻⁶ pose is a crossing deeper than the band; if it is a valid body it is kind 3); the tour and the whole suites; drum/lune valid rows' cost; Interval-specific behaviour beyond the rows above (both scalars ran and agreed on each). Times are from one 4-core box at `-j 3`, not alone.

**Off the question.**
- `Uncertified { shared, Departure }`'s text says the faces "touch through" the shared edge when the undecided cells may be metres from it (the stop-40 refusals of the tongue rows). If any routed refusal keeps that variant, it should name where the undecided pair lies, not the edge.
- The same side-change reading is valid for faces sharing only a vertex and for a face against itself (PR 8359's classes 2 and 3), where distance still convicts; worth one finding for all cells that share nothing, rather than a routed-only arm.
- The `[topology.tiers]` sentence is new ratified text and E7's is a design choice, so both wait for Ev.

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

