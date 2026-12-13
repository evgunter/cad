You are designer C in this round; the others are A and B.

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

