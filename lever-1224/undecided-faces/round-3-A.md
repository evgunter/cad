# Designer A, round 3

**Position.** Link on "not decided two" (held). Ask again after every operation, read values at rest, and close the run before it acts (**moved**, to C). With that I have no open disagreement with C on the rule.

A *run* is a chain of linked neighbours. A record *holds* it when every point of it is within ε of that record. *Closed*: where a record holds the run, its neighbours are read again as if the run already lay on that record, and any not decided two joins, before anything is merged.

## 1. What links a run: pairs not decided two (likely; held)

**B's split flat top counts against me. The result is less neat, not wrong.** Two coplanar faces stand, each right to within ε. It needs an in-band neighbour, and a pair is in band only where *both* faces are narrow: a 1 mm top reads two against any facet turned by more than 0.6° at ε = 1 µm. One case is worse than untidy: exact duplicates of one plane fix no edge between them, so their edge refuses under its own name. That is so under Zero links too, whenever the set is unheld.

**The rounded cone counts against Zero links, and as built there the result is wrong:** a sound solid refuses (`MissInBand`; run by C).
- B's repair is that "holds" should include the re-described edges staying within ε. By reading, that removes the refusal, and with it the result is only less neat: printing noise still picks which facets merge (270 became 140 in my model).
- B says the shift is the same beside a neighbour decided two. The formula is, the size is not. The shift is about ε/θ. Decided two means θ × width > 10ε, so the shift is under a tenth of the wider face. In band it can be the whole width.

**Whose decision:** a detail, once Ev allows undecided neighbours to stand. **Acceptable to me as a final state:** Zero links, but only with B's stronger "holds".

## 2. Asked again, values at rest, run closed first (likely; moved)

**What moved me:**

1. **Closing the run answers both arguments I held on.**
   - *My dimple.* I ran it through C's code. Unclosed, the merge leaves two faces, and a value check then refuses them. Closed, the next face joins the run first, no record holds the whole, and all six faces stay as drawn. So the check never meets a result it must refuse.
   - *"An unrelated later cut changes faces it never met."* After a closed merge, every neighbour of the merged face is decided two from it, and an unheld run reads the same again. A second pass takes nothing. This follows from the rule, and C's 4,000 profiles agree.
   - *The ramp to 13* closes to one face in every listing order.
2. **The half-bars are not a corner case.** I took 20,000 random folded profiles and compared "build wide, then cut" with "cut, then build" (`/tmp/claude-0/s/270476446790/scratchpad/designers/a/hist.py`; planes only, a model and not the kernel):

| | face count depends on which came first | farthest a point moved over both operations |
|---|---|---|
| asked again, closed | 77 (0.4%) | 1.73ε |
| asked once | 4,698 (23%) | 1.00ε |

   Under asking once, the half-bars' seven faces are a less neat result, not a wrong one. But a rule whose answer turns on the order of building a quarter of the time in this model has made that order an input.
3. **Two of my supports were weaker than I said.** `[operations.operators]`, "a meeting inside an operand", is about pieces of material meeting, as its bolt and plate show. C reads it rightly. And asking once needs every operation to name its new pairs, which nobody has checked.

**What did not move me, and stays as a cost to tell Ev:**
- A cut that narrows both faces to within ε of one plane merges them. The merge is reported, and a reference to either face then has to be re-bound to the merged one.
- A point can move by up to ε again in each such operation: 1.73ε over two, above. PR 8544 set the bound per operation, and `work/topo/cross-operation-drift-…` holds the rest.

**The move depends on closing the run.** If the closed run proves unbuildable, for curved faces say, then the check at rest must compare records only. An unclosed merge with a value check refuses its own correct results.

**Whose decision:** that a cut may merge two faces it narrowed is Ev's, because it needs a sentence of `[intrinsic.absolute]` changed. How the run is closed is a detail. **Acceptable to me as a final state:** asked once with records compared at rest. It is sound, moves less and is simpler. It loses on the order of building.

## The question beneath

**One sentence for `docs/DESIGN.md`:**
> How a finished body's boundary is divided into faces is a question about the solid and the surfaces it wears, so an operation that changes how far two faces run asks it again, and the order in which the body was built is no input to it.

**What gives way: `[intrinsic.absolute]`'s "nothing re-asks the question from values", narrowed.** The clause is there because closeness is not transitive: once cells are glued, re-reading them could tear or chain them. That reason covers *where* the boundary is and which cells are one, and there it stays whole: a merge is never undone. It does not cover two faces still standing side by side. Their reading is about their extents, and a cut gives them new extents.

`[intrinsic.contingent]` holds, since the order of building is exactly what it names.

**"Unique" in `[topology.conventions]` also gives way.** No rule on closeness can deliver it: 77 profiles still differ, because a merge that has happened is not undone. The sentence above says the order is no *input*. It does not promise that no trace is left.

## Text that differs from my round 2

`[intrinsic.absolute]`, after "nothing re-asks the question from values ([verdicts.closeness])":
> Cells made one are never read apart again. Whether two neighbouring faces can be one is a question about how far they run, and an operation that changes that asks it again.

`[verdicts.consumers]`: unchanged from my round 2.

`[topology.conventions]`, replacing my round 2 text:
> Neighbouring faces are one where one record that they wear is shown to hold them all, and otherwise they stay as they are, whether or not their surfaces were shown to be two. The question is put to a whole run of neighbours, since merging part of one would be a guess at which part. Every door that can leave a run to merge ends with that merge, always reported. *Today's means:* a run links every pair not decided two, and takes in what it would link to once merged, before it acts.

"The unique complex with maximal faces and edges" becomes "a complex with maximal faces and edges".

`[topology.tiers]`, replacing my round 2 text:
> **Maximal faces and maximal edges**: nothing at rest that a merge or a join would still take ([topology.conventions]). A run that the merge leaves is no defect.

## For Ev
1. May neighbouring faces not shown to be one surface stay two in a valid body, runs that no record holds included? Recommended: yes.
2. May a cut that narrows two faces to within ε of one plane merge them, as both trees do today? Recommended: yes, with the `[intrinsic.absolute]` sentence. On no: asked once, with records compared at rest.

To say beside them: PR 4251's joins are left alone, and a pair at exactly ε may be one face or two by rounding.

## Confidence
- No refusal for doubt: sure.
- Links on "not two": likely.
- Asked again with a closed run: likely. A second pass takes nothing: sure for planes, by argument and C's model; unsure for curved faces.
- Not built by anyone: the closed run. Build it, and run the dimple and the ramp, before the text says "today's means".
- Still needed in the same unit: `one_plane_along` must not refuse two planes decided one that still fix a line, or finely faceted cones refuse at their edges once its reach is narrowed.
