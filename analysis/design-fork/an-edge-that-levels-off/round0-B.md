**Designer B: an edge that leaves a shared vertex and then runs under ε over the other face**

## Recommendation (likely)

**Such a body is embedded, and nothing in the embedding question should answer to the length of the hug.** What decides it is what the ratified text already asks:
- Tier 3 settles which side the edge leaves on, at the vertex.
- The *head* (the stretch within K·ε beside what is shared) may be any length and any height within the band.
- The *rest* must exist and stand more than K·ε clear.
- The pair proof must show the edge strictly to one side.

A hug at 0.3 ε and one at 5 ε are the same case. The text should say so outright, because the question has now been raised twice. One sentence of the pair proof should also change, so that orders one and two agree.

## Premise corrections

1. **PR 9753 called this "a soundness hole". It is not one.** The edge never meets the face, and it clears the band later. By `[topology.census]`, for cells that share a vertex "the number is their largest distance… A definite number is a legal configuration, however thin", and the length of the in-band neighbourhood is not measured.
   - PR 9753's edit 2 still stands on its other ground: a body's tangency is legal only where tier 3 reads its side.
   - Ev should be told about both this and "With a tie present, tier 3 refuses the same hug", which holds only where the bend at the vertex is small.
2. **Long in-band stretches are already valid.** Take a flat 3 m wedge whose far end stands 1.01 bands up. Its far vertex clears, so the question passes it. It runs within the band for 2.97 m and under ε for 0.30 m. A limit on hug length would contradict that, or need to tell the two apart by shape.
3. **The two refusals on the board (the slope pose and main's bend pose) are missing readings, not findings.** The pair budget ran out.

## Why this is right as a final state

- **No distance separates the hug from a wedge.** Both lie within ε of the face beside the vertex, and both end up clear. Only a length along the edge differs, or a ratio of lengths. Either would be a new dial, against "ε is a distance and nothing else". PR 8452 and PR 8533 removed lengths from this proof.
- **What is conceded is a depth, not an extent.** On PR 8059 Ev asked how deep a conceded crossing goes, and was told under ε "over a wider patch". A positive hug concedes less than that: it does not cross.
- **It scales.** Horns, thin wedges and fillet run-outs all get one answer at any size: valid if the side is decided and the edge gets clear.
- **What it leaves possible:** a feather 0.3 nm thick for 3 m finishes. A later operation that puts a vertex on that stretch refuses, because the new vertex is a part inside the band. The same is true of any wedge.
- **A consequence to accept:** cut the same edge into two carriers at 3 m, and the first piece has no rest, so it refuses. Every part already behaves this way.

## Text (`crates/topo/README.md`, "The embedding question")

**1.** In "An unshared edge that meets what they share", after the sentence ending "its greatest distance is at most the band and ε.":

> "A head has no greatest length, and how low it runs within the band is not asked: a flat wedge, a horn and an edge that levels off just over the face before it lifts are one case. That the edge does not meet the face there is the pair's proof; that it gets clear is its rest."

**2.** In "A side, and the order it is read at", replace "The coefficient is the derivative of that order, up to a constant." with:

> "The coefficient is the offset, less the rest, divided by those factors. Today's means: the derivative of that order, up to a constant, which encloses it."

This is needed because an edge that leaves at slope 1e-2 and levels at 0.3 ε has derivative zero on the level stretch, while height ÷ distance stays at least 1e-10 out to 3 m (checked numerically). The quotient's sign is exactly "strictly to one side"; the derivative's sign is a stronger condition the body need not meet. The depth formula keeps its form, since half the least second derivative bounds the quotient from below.

**3.** Beside "That the two curvatures are apart is tier 3's fact…":

> "That fact is the side at the vertex. It says nothing of how high the edge stands further along."

`[topology.tiers]` and `[topology.census]` need no change.

## Who owns what

| Check | Refuses | Names |
|---|---|---|
| Tier 3 | a side the vertex's jets do not decide | vertex, two edges |
| Rest | an edge that never clears, or that returns within the band | edge, face, gap |
| Pair proof | an edge on or through the face; no side read | the faces, and the contact or the crossing |

Keep tier 3's sagitta. `[tolerance.epsilon]` allows an angle or bend metered at a reach, and PR 8533's rule covers only the pair proof. So a hug that is one faint parabola still refuses, as "side undecided at the vertex", while one with a decided bend that dies passes. That asymmetry is acceptable: the first is a refusal to decide, not a finding against the body.

## What it costs to build

- **The rest must be asked before, or together with, any quotient reading (sure).** For the returning quartic `x²(x−3)²/10 + dip·x²/9`, height ÷ x² is positive everywhere. One cell could therefore certify it with its dip in the band, and only the rest refuses it. Where the rest stands down (box scalars), the quotient must stand down too.
- **Main:** wire the rest (dispatched). `injective::parts` goes with PR 8537 and `tied_parted` with PR 8634; both PRs are open.
- **Branch:** `held_to_ties` decides a sagitta at the tie's arm inside the question, and its doc says tier 3 decides "how far the two stand apart". That reason is false.
  - Final state: tier 3 keeps the edge-against-face side (the open P1 row on an edge tangent inside a face's corner), and the gate reads only that fact.
  - Until then the sagitta only adds refusals, so it can stay with its doc corrected.
- **Until a quotient reading exists,** the slope pose should refuse naming the reading it lacks, not a budget. File it; it blocks nothing.
- **Tests:** `an_edge_that_hugs_the_face_it_left_is_not_certified` keeps its verdicts, but its reason becomes "side undecided". Add the dying-bend hug as a must-certify.

**Must certify**
- Dying-bend hug at 0.3 ε, 5 ε and 30 ε.
- The slope pose at the same heights, once the quotient exists.
- The same bodies scaled.
- The 3 m wedge at 1.01 bands.

**Must refuse**
- Levelling at exactly 0, or at −0.3 ε.
- A hug that never lifts.
- A lift and return to 0.3 ε or 3 ε.
- A crossing deeper than the band.
- The faint parabola (tier 3).

## Alternatives

- **Refuse a head longer than some length or share of the edge.** This is a new dial, and it refuses wedges the text accepts.
- **Refuse a head longer than the vertex's slope or bend predicts.** It needs a factor nobody can name, multiplies a rate by a length, and refuses ordinary run-outs that flatten.
- **Refuse a level stretch or a dip inside the head.** Ev's PR 9619 rejected the dip form, since the band cannot tell it from contact.
- **Call a sub-ε stretch an unrecorded contact.** This is the strongest rival, because a Zero elsewhere means coincidence. But every shared vertex has such a stretch, so it again needs a length.
- **Tier 3 reads the actual height instead of the sagitta.** It duplicates the rest and lets a vertex side no jet decides pass.
- **Leave the text alone.** The verdict then depends on whether one cell happens to hold the hug.

## Framing and ratified text

I reject the framing in part: "what should such an edge answer to" assumes a missing check, and none is missing once the rest is wired. The pair proof's coefficient is what is too strict.

I do propose changing ratified text. Edit 2 alters a sentence I take to be from PR 9909 (agent-written; Ev: "this looks good!"). I did not trace it with `git log -S`. Edits 1 and 3 clarify. All of it belongs in one `[ev]` PR, since Ev was told this body is a hole.

**Confidence:** hug valid, likely; no principled length limit, sure; quotient edit, likely (separable, no enclosure built); branch sagitta redundant once tier 3 keeps the fact, likely.

## For the orchestrator

- **Unexplained:** the brief says `z = c·x²` to d with its tangent line beyond certifies at order two. `bends_past` needs the second derivative's lower end positive over the whole side, and it is zero on the line. Ask the lane which reading passed. If it was this one, it is a defect.
- **Wrong words:** `TieRefused::Narrow` says two edges "stand within the band of each other along the shorter". From the formula, the 0.3 ε parabola body stands about 0.1 m clear at x = 4.
- I built and ran no kernel code.

Designer B
