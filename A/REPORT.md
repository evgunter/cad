# Where a wall that is not beside the opened face stops

## Recommendation

**Every wall has its own end at the opened face, by the mode, whether or not its face shares an edge with it. An end
ends its own wall alone.** A wall runs on past a convex edge as it does in the closed shell. Where it so comes to an
opened face it ends on a strip from the line where its face's surface, carried on, meets the opened face's surface.
Where the two faces share an edge, that line is the edge, and this is today's sentence. (`likely`)

For the bar this gives a flat rim from the chamfer's edge to x = t, at the drawn height, with the side's wall t thick
all the way up. That is a cup with a chamfered outer rim, and it turns steadily into the plain box as the leg goes to
nothing.

The reason: **flat and mitred already work this way, by their definitions.** Flat's cavity is bounded by every moved
face and the opened face, so the side's wall runs to the opened face whatever the chamfer does. Mitred is "the closed
shell less the opened faces' share", so the side's wall ends halfway between the side and the opened face, on the
plane through the line where their surfaces meet. Ev's identity (the walls of two sets of faces fit with no gap and no
overlap) holds only so. Square is then the same construction with its own setting, which is what `[one-way]` asked of
the modes in PR 10989. It is one rule, and it takes a case away: "beside" stops being a condition.

A question to Ev is warranted, but it is small. The page's words rule out what the code does (`likely`), and they do
not choose between the remaining readings where the far wall leans in.

## Premise check

1. **The statement's facts hold.** Strip end (1.107t, H − 0.707t), 0.8t at the top of the side, and refusal below a
leg of (1 − 0.707)t = 0.293t, where the moved chamfer has no width left between the moved side and the strip.
2. **The page is not silent on the code's reading.** "A wall lies between a kept face and the same face moved in by t"
is not so for the side at 0.8t. "At a convex edge each runs on into the other, and both are kept" gives no licence for
one wall's end to cut the other. The page says "its end included" only of a re-entrant edge. The tracker row says the
same of a corner: "keep both walls whole... the neighbour's inner side runs on up to its own end".
3. **What the page lacks** is where the side's wall, kept whole, stops. "Beside an opened face it ends on a strip"
speaks only of faces that share an edge.
4. **Provenance.** These sentences came in with commit 637c46dcb1f (PR 10989). Ev approved the three modes in that
PR's body ("sounds good!"). Ev did not word the sentences on how walls join. They are agent text approved in passing.
5. **What the case is evidence of, one level up.** The offset doors keep the body's faces: an inset that uses a face
up refuses, in the closed shell too
(`work/shell/a-closed-shell-whose-round-vanishes-beside-a-crease-does-not-say-what-to-change.md`). So a closed box
with a 45° chamfer of leg under 0.586t, or a round of radius under t, refuses today as well (`likely`, read from the
row, not run). The "common thing on real parts" is refused more widely than at openings. The definition `B −
offset_inward(B, t)` has an answer there. See "Off the question".

## The four readings, as final states

Section of the bar; upright side at x = 0; 45° chamfer of leg L; top opened.

| | Result near the rim | Side's wall | As L → 0 |
|---|---|---|---|
| **Own end** (recommended) | flat rim from x = L to t at height H; the chamfer's square end shows below it only once L > 0.293t | t everywhere | the box, steadily |
| **Neighbour's end cuts** (the code) | one 45° bevel from (L, H) across both walls | 2L thick at the top of its face | wall goes to a knife edge, then jumps to the box |
| **Stops at its own edge** | a ledge at height H − L from x = 2L to t, with a sharp ridge of height L standing on its outer part | t, but only up to H − L | the box, steadily |
| **Runs to the opened face, always flat** | as "own end" here | t everywhere | the box, steadily |

- **Neighbour's end cuts.** A face of no width decides a cut of finite size, and its direction is the vanishing
  face's. This is the jump Ev objected to in PR 10989, and the wall is thinner than t behind its own face. Under
  mitred the same reading breaks the identity. It loses. (`sure`)
- **Stops at its own edge.** This is "the kept faces thickened along their normals, cut off at the part", read face by
  face. It is one rule and nothing jumps. It loses because a wall then ends at an edge between two *kept* faces, where
  nothing was opened, which no wall does under flat or mitred, and which PR 10226 excluded ("two of them that share an
  edge join there as they do in the closed shell"). A person sees the rim of a chamfered cup sink by the leg and grow
  a knife ridge. (`likely`)
- **Runs to the opened face, always flat.** It agrees with the recommendation for an upright or outward-leaning side.
  For a side that leans in, it gives a flat rim beside a chamfer of any leg and a square one with none, so the rim
  jumps as the chamfer vanishes. It also borrows flat's end, which the page forbids ("None borrows another's end"). It
  loses. (`likely`)
- **Own end** leaves possible: a rim that is part flat and part square with a step between, and a moved face that
  shows in two pieces (below and above the chamfer's end). Both are consequences of square ends at different heights,
  which Ev accepted. It needs a kept surface carried on to the opened face's surface. A spline wall has none, and
  refuses.

Reversible: yes, each is a different reading of one sentence and no stored value changes.

## What the recommendation gives

- **Chamfer, leg 0 to more than t** (45°, upright side). L ≤ 0.293t: flat rim t − L wide, inner side straight at x =
  t, nothing of the chamfer inside. 0.293t < L < t: flat rim t − L wide, then the side's inner face drops t − L, then
  the chamfer's square end stands out as a rib (L − 0.293t proud, at most 0.707t). L ≥ t: the plain square end of the
  chamfer, as today. The shape never jumps. The count of faces changes at 0.293t and at t.
- **A small round, radius r, tangent to both.** r < t: flat rim from x = r to t, and the round's wall lies wholly
  inside the side's. r = t: the rim has no width. r > t: today's end, upright and t high at x = r. Steady through r =
  t. The page's refusal "beside a round whose radius is no more than t" is then a *Not yet* and not part of the
  definition.
- **A side that leans.** Leaning out or upright: it ends on the opened face. Leaning in by θ: it ends square, on the
  strip from the line where its plane meets the opened face, dipping t·sin θ, and cut off by the part. The chamfer's
  own wall stands above that as a sliver no higher than about L·tan θ. As the chamfer vanishes this is exactly the
  square end of a side beside the opening.
- **A re-entrant edge.** Already on the page. The walls there are what lies in both, so each is carried on "its end
  included". If the face between is used up, the far wall's moved face runs on to the opened face and ends by the
  mode. Example: an upright side under a short outward flare has its inner face straight up to the opening.
- **Two or more faces away.** The same sentence. A wall runs on through each convex edge and ends where it reaches the
  opened face. It shows only where the nearer walls' ends leave it uncovered. A round cut into flat facets gives what
  the round gives, in the limit. A face reached through no chain of edges is never read: walls join as their faces do.
- **A corner in three dimensions.** A box with chamfered rim edges, L ≤ 0.293t: a flat rim all round and a plain
  inside corner. For larger L the two ribs meet as the two chamfers do. Where one side has a chamfer and its neighbour
  has none, the rib runs into the neighbour's wall, and the step is part of that wall's inner side, which is a kind of
  face that the page has. With leaning sides more ends stand at different heights, so "three walls or more end at
  different heights" refuses more often until it is built.
- **Two opened faces beside each other.** A wall has one end at each opened face that it reaches, and is what lies
  behind both. Nothing new is needed.
- **Flat.** Already this rule. But flat itself jumps here: beside a 45° chamfer the rim is L + 1.414t wide for every L
  > 0, against t at L = 0, because the chamfer's moved face is carried to the opened face however short the chamfer
  is. That follows from flat's definition, and is its known cost beside a narrowing mouth. Beside a round, flat
  refuses and names square. (`likely`, from the definition, not run)
- **Mitred.** Already this rule. For L < 0.586t the chamfer's moved face is used up, and the mitre has two parts:
  halfway between the chamfer and the top, then halfway between the side and the top, down to (t, H − t). Steady as L
  → 0.

## The sentence for the page

In place of "Beside an opened face it ends on a strip, from the edge that the two share to that edge's place on the
moved face":

> A wall ends where it comes to an opened face: on a strip from the line where its face's surface meets the opened
> face's, to that line's place on the moved face. Where the two faces share an edge, the line is that edge. An end
> ends its own wall. At a convex edge the wall beside it runs on to an end of its own.

The modes' three bullets then need "the edge" read as that line, and no other change. It is one rule for the three
modes, and it removes the word "beside" as a case.

## What the orchestrator needs

- **For PR 10930.** Its body for 0.293t < L < t is not the page's (`likely`): the side is thinner than t. Under the
  recommendation every 45° chamfer with L < t beside an upright side differs from what the code makes. If the lane
  cannot build the result yet, the honest state is a named refusal and a *Not yet* row, ranked high, since it is the
  chamfered or rounded cup.
- **The question for Ev**, if asked, is one: "does a wall that is not beside the opening end there by the mode all the
  same, so that a chamfered cup keeps its flat rim?" One picture of the bar under the four readings carries it.
- **Not checked.** I ran no code. I did not read `shell.rs` beyond the head of `square_end.rs`. The 3D corner is
  reasoned from the section and the page's step sentence, not computed. The numbers are for flat faces in section.
- **Unsure.** What the end is where a wall reaches the opened face but its surface does not meet that face's surface
  nearby. I would refuse there.

## Off the question

- **A face that the inset uses up refuses everywhere**, and the page lists it under *What refuses* (`MovedEdgesMeet`)
  and not as *Not yet*. By O4's own definition the hollow exists. This decides whether a box with small chamfers or
  rounds shells at all, closed or opened, and it is the larger gap behind this case. It belongs in `work/shell/` as
  its own row, and perhaps as its own question. I filed nothing, as the dispatch said to push nothing.
- **Flat's jump beside a small narrowing face** (above) may deserve a line in the page's table of what flat gives up.

