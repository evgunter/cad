# Designer A, reconciliation round 1

## Recommendation

- **Difference 1: I move to B's three facts (likely).** My containment step was unsound as I wrote it.
- **Difference 2: R1, now likely rather than unsure.** R2 is acceptable only as a step.

Your reading of the agreement is right: the embedding question is the one reader of a meeting no tie states, between two solids as within one, and no record excuses a face pair.

All of this is by hand; I ran nothing and started no builds.

## 1. How overlap is ruled out where the solids touch

**My earlier argument is answered, and it loses.** I wrote that a connected shell holding a tie read Rest is outside the other solid, because it "can change side only at another tie". It can also change side at the *same* tie's edge, through a sheet the Rest reading never covered. My rule is sound only if sides are read for every sheet of both solids leaving every tie, rims included. That is one reading per tie kind and per carrier pair, and its gaps are exactly the tree's known holes:
- `TouchUnreadable` on curved faces;
- `tier-3-prime-reads-no-side-between-coincident-curved-edges`;
- the events "taken on the pair's word" in the declared-only row.

B's fact 3 asks one generic reading, a point in or out of a solid, away from the touch. It leaves no per-kind completeness to argue.

**What moved me** was the I-profile, not B's "sides are in the band" (see the last paragraph of this section).

**The cases, by hand.**

| case | mine (sides at each tie) | B (a point per piece) |
|---|---|---|
| Closed curve tie, valid (ball less tube, rim) | Passes, if the curved wedge lane exists; it does not today. | The rim cuts each boundary into pieces; each has a point outside. Passes. |
| Closed curve tie, lens overlap (boundaries cross along the circle) | Fact 2 certifies it, since they meet only on the circle. Caught only by the curved wedge reading. | The cap of A inside B is a piece with a point inside. Caught. |
| Tangent line, from outside (two rods on a ruling) | Opposed normals and κ_rel > 0 read Rest; needs a jet lane per carrier pair. | The wall less a ruling is one piece; one far point is outside. Passes. |
| Tangent line, from inside, valid (rod in a wider bore) | Opposed, κ_rel > 0. Passes. | The rod's point is in the bore's void, the bore wall's point is outside the rod. Passes. |
| Tangent line, from inside, overlapping (rod inside a solid cylinder) | Aligned tangency, not Rest. Caught. | Fact 2 passes (they meet only on the line); the rod's point is inside. Caught. |
| Area seat with its rim, valid | Passes. | Passes, with repair (a) below. |
| Seat with a keel hanging into the block | **Passes the overlap** unless the keel face's departure from the rim is read as a side. | The keel is a piece bounded by the rim, with a point inside. Caught. |
| The I-profile through a slab | **Passes the overlap** on the patch interiors' opposed senses. The waist walls leave the rims into the slab, and nothing reads that sheet. This is main's wrong clear. | The waist walls between their tied edges are a piece; a point reads inside. Caught. |
| A solid wholly inside another, touching at one point | Aligned tangency. Caught, where a lane reads it. | The boundary less a point is one piece, with a point inside. Caught. |
| The same, valid: a ball in a cavity touching its wall | Passes. | Passes: ball, cavity shell and outer shell each have a point outside. |
| A shell with no tie, floating inside the other | Vertex probe; a curved shell may have too few vertices. | The same per-piece point. Caught. |

I found no case where B passes an overlapping body. I found none B can never pass, apart from a piece lying wholly within the band of the other solid, which fact 2 already refuses as a sliver.

**B's sufficiency argument holds (likely), with two repairs to its wording.**
- (a) **Pieces are the components of ∂A less every tie locus, area ties' closures included.** As written ("remove the curve and point ties") a seat's interior is, or lies in, a piece that sits on ∂B and can have no point outside. The seat is answered by its opposed senses; fact 3 is asked of the rest.
- (b) **"Decided outside" must mean off B's closure by more than the band**, so that a neighbourhood is outside. The argument needs that step.
- With those:
  - A boundary point of the overlap U on ∂A off the ties has a neighbourhood outside B. So it is not in U's closure.
  - Hence ∂U lies on ties.
  - Area interiors are excluded by the opposed senses.
  - What remains is curves and points, and those cannot bound a non-empty bounded open set in space.
  - So U is empty.
- It needs fact 3 in both directions, as B states.
- A consequence B did not draw: fact 2 makes the side constant along a connected tie curve. A piece cannot be outside beside one stretch and inside beside another.

**What B's answer costs.** Fact 3 needs the components of a face cut by tie curves that are not edges of that face: a tube's rim circles on a plate's top, an edge lying in a face. That is a planar arrangement on the face, and nothing builds it today. B's item 4 ("per piece, not per vertex") understates it.

**Where I hold part of my answer.**
- "Each made in the band" is too strong. Where sheets leave a tie transversally, the wedge order is a first-order angle and is definite.
- Such a reading *is* a decision that the piece leaving that tie is outside. So it is an admissible means for fact 3 on that piece, and it needs no arrangement.
- It is a means, not the principle. It fails exactly where coverage of sheets is incomplete, and at tangencies.
- Within one solid there is no "other solid" to be outside of, so the sides at a tie stay as PR 8574 has them. That asymmetry is real and should be said in the text.

## 2. R1 or R2

**R1: inside a group, every cross-solid pair goes to the question, line-bounded planar pairs included.**

- **What moved me.** B's "finding and proving separate": the sweeps propose touches and fact 2 proves the list complete. Under R2, completeness for planar pairs is still argued lane by lane, and `Declared::confine` / `Declared::holds` still let a confirmed planar face pair answer for events on its word. The I-profile is all planes.
- **R2 is no longer unsound once fact 3 runs on every kind.** That is why it is acceptable as a step, and B's G says the same.
- **My earlier worry stands as a cost.** `UnrecordedContact` names two faces and a place, not the finer cell pair. The sweeps can still supply the name as proposers.
- **A hazard to R1 as built today.** B measured a rod 2e-8 off a plate exhausting the budget on pairs arm 1 clears. The whole-pair separations must stay as the walk's first reading.

## Ratified text

**Principle.**
1. Two faces of a body meet only at its ties. Whether they meet anywhere else has one reader, whichever solids they lie on.
2. A tie states where two cells meet. It states no side and answers for no other part of either face.
3. Two solids of a body share no material: every piece of either boundary lying between ties is outside the other solid.
4. Embedding stays each solid's promise. What a meeting or overlap between two solids means is the asker's:
   - the op's defect inside its own result;
   - a finding at a `⊔`, or for material a blend added (PR 7068).
5. "Cannot tell" refuses, naming the tie or the pair and the reading it lacks. It is never "may overlap".

**Today's means, marked as such.**
- The embedding certificate's walk, and its tie readings kind by kind.
- Whole-pair separations (box gap, turned directions, depth gap) tried first.
- Fact 3 by one point per piece through the point-in-solid door, past the band.
- A first-order wedge reading at a tie, where it covers the piece.
- An area tie answered by opposed senses.
- Pieces found by cutting each face along the ties that lie in it.
- The census's sweeps as proposers at a `⊔`.
- Scope by PR 7068 decision 3 and the per-pair carry.
- The sides at a tie within one solid, as PR 8574 has them.

The sentences to change are the ones both reports list: "never of two solids' faces", "between two solids the census's", and README C2's clear list.

## Confidence

- B's three facts over my sides-at-ties: likely.
- The sufficiency argument with repairs (a) and (b): likely.
- My rule passes the I-profile and the keeled seat unless every sheet at every rim is read: sure.
- R1: likely.
- That tangent ties' fact 2 can be certified from the kept κ_rel: still unsure, for both of us. B's probe certified none of them.

## For the orchestrator

- B's door-census list should gain: the arrangement of tie loci on a face (fact 3's pieces), and the definition of a piece with area ties' closures removed.
- My first report's point 3 (a shell holding a Rest tie is outside) is withdrawn.
- My first report's point 5 (keep every finding where the asker reports rather than refuses) stands; B did not address it.
- Read for this round: `/root/.local/share/cad-work/xs-round1/report-b.md` and `/home/user/cad/work/atrest/declared-only-meetings-clear-at-the-census-gate-unread.md`. Nothing else new; no memory used.

