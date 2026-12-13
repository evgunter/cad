
## (EMBED designer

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
