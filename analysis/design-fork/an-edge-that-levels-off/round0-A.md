# Fork 6: the hug. Designer A

## Recommendation

**A head must be leaving as well as within the band, and the head-and-rest ask owns that.** "Leaving" is read as a sign, in the same way a side is read at its order of contact. A stretch of an unshared edge that is within the band of the other face and is not leaving refuses, naming the edge, the face and the gap, as a rest inside the band does. (likely)

A hug under ε and a hug inside the band are one case. Neither is embedded when it runs level. A departure that keeps rising, however gently, is a thin wedge and stays embedded.

## Premise check

1. **No distance and no length can tell a hug from a thin wedge.** A wedge at slope 1e-10 is within ε of the other face for 10 m. Ev ruled that such a wedge is legal whatever its angle (PR 8452; `[topology.census]`: "does not measure its extent"; PR 8533: no rate times a length). To the model's precision the 0.3 ε hug is that wedge. Only a sign can part them: the wedge keeps leaving, and the hug stops.
2. **The concept is already ratified, and the README's head dropped it.** DESIGN `[topology.tiers]` says an edge "stays within the band only as it leaves". The README defines a head only as "within the band" (PR 9619, agent text, Ev's "sounds good!"). So the head admits anything in the band, which is why both 0.3 ε hugs pass it with a 3.0003 m head.
3. **The certificate as written already refuses a level run, at both orders.** Its leading coefficient is "decided one sign" over the piece, and on a level run the first and second derivatives are both zero. So the measured difference between the orders is the branch departing from the text, not a gap in the text. I did not trace which reading admits the bend-then-level body. The doc comment of `held_to_ties` in `injective.rs` on the branch says "an edge that hugs the surface for metres has a sign too. Tier 3 decides that", by a sagitta at the tie's arm. (unsure of the mechanism; sure of the comment)
4. **Tier 3's tie is a promise, not a measurement.** It is the jet at the vertex levered at an extent. A bend that dies keeps the promise at the vertex and breaks it along the edge. The README already gives the measurement to the distances ("How far the faces part is asked by the distances between faces that meet"). PR 9753's sentence "With a tie present, tier 3 refuses the same hug" was wrong, and the new PR body should tell Ev so.

## Argument

- **One concept, one reading.** "Leaving" exists in the certificate (order of contact, signed coefficient) and is missing from the head. Using the same reading for both removes the second, looser description of the same stretch.
- **It anchors in what the user wrote.** An edge that rises to 0.3 ε and runs level for 3 m is a coincidence the user did not state. An edge that keeps rising is an angle the user wrote.
- **The refusal becomes named.** Today the level hug refuses by a spent pair budget, on a cell pair, although the text says the certificate "answers for no part of a boundary". The edge is a part of the boundary, so the distance ask should answer for it.
- **It is free of scale.** It reads a sign and two distances against the band, so the same body at another scale reads the same.
- **It costs no valid body the certificate does not already refuse.** Wedges, horns, fillet run-outs and the branch's certifying rows are all monotone.

## Design text

In `crates/topo/README.md`, "An unshared edge that meets what they share", replace "Every point of a head is within the band of that face, to the model's precision ([tolerance.measure]). Today's means: its greatest distance is at most the band and ε." with:

> Every point of a head is within the band of that face, to the model's precision ([tolerance.measure]), and the edge is *leaving* that face there: followed away from its end, its offset from that face grows. That is read as a side is, at the edge's order of contact with the face: beside the end, the derivative of that order is decided one sign off its enclosure, and past it the first derivative is. No band and no length enters it. Today's means: a head's greatest distance is at most the band and ε, and the sign is read on the face's own surface function along the edge. A stretch that is neither leaving nor more than the band from that face refuses as a rest inside the band does, naming the edge, the face and the gap.

In "How those distances are read", the head bullet gains: "and whether it is leaving, by the sign above".

DESIGN needs no change; this builds its existing phrase.

## Final state

| Body | Verdict | Read by |
|---|---|---|
| level at 0.3 ε for 3 m, leaving at slope 1e-2 or by a bend | refused, gap 0.3 ε | head |
| level at 5 ε | refused, the same family | head |
| level at 29.5 ε or 30 ε | embedded | the level run is a rest that clears |
| returning hug | refused | rest, as today |
| edge lying in the face | refused | no sign at any order |
| thin wedge, cusp horn, fillet run-out | embedded | head, monotone |
| `c·x²` then its tangent line; the dying convex quartic | embedded | head, monotone |

**What it leaves possible.** A hug with a residual positive slope (say 1e-13) is embedded. It is a thin wedge whose angle changes. Refusing it means refusing wedges by angle, which needs a length and would reverse PR 8452 and PR 8533. I do not recommend that here. Put it to Ev as the stated limit.

**A valid body it refuses.** A fitted edge with ripple under ε, in a wedge thinner than the ripple's slope (about 1e-6 rad). The certificate refuses that body today, by budget.

## What to build

- **Main:** `within_band_from` and `split` in `part_distance.rs` gain the sign per head piece, reusing the certificate's side reader. It lands with the wiring already dispatched (`embed/rest-ask-wired`). The refusal is the existing in-band family, with its recourse.
- **Branch:** the order-two coefficient is signed strictly over the piece, with level pieces left to the head. The sagitta at the arm proves no apartness. Correct the `held_to_ties` comment.
- **Rows:** the seven above at both orders and at ε scaled by 1e±3, plus the residual-slope hug pinned as embedded with a note.
- **Check:** `injective::parts` and `injective::tied_parted` multiply a rate by an extent inside the certificate's module. Either they only select which edges are owed a reading, or they breach PR 8533 decision 1. File whichever it is.

## Alternatives

- **Call the hug embedded and give the level run a proof** (a non-strict sign plus the vertex's). It is exact and coherent. It builds a new reading for bodies no construction makes. It contradicts DESIGN's "only as it leaves" and the must-refuse rows Ev approved on PR 9753. It also blesses 3 m of closeness under ε that the tie does not explain. This is the second choice.
- **Leave it to the pair budget.** The refusal is unnamed and sits on the wrong owner, and the two orders stay different on the branch.
- **Bound the head's length, or compare its height with rate × distance.** Both are a rate times a length, and both refuse valid thin wedges.
- **Give it to tier 3.** Tier 3 reads jets at a vertex. The hug is a fact along the edge.
- **Treat under ε as an unrecorded contact, apart from in-band.** No record can hold part of an edge, and `[tolerance.recourse]` (i) wants one story for both.

## Confidence

- Hug and thin wedge can be parted only by a sign: sure.
- The head is the owner: likely.
- The residual-slope hug should stay embedded: unsure. This is Ev's call.
- The branch's mechanism: unverified.

## Framing and ratified text

I reject the framing in part. The question is not what the certificate should add; it is that the head lost "as it leaves".

I propose changing the README's head sentence. Its provenance is PR 9619: agent text that Ev approved in passing. The change tightens it and does not reverse it. DESIGN is unchanged.

Not checked: whether the head's sign can be read where the edge's feet fall outside the other face's trim. I assumed it refuses there.

Designer A
