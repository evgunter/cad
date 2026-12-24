# Designer report: two neighbouring faces not shown to lie on one surface or on two

## Recommendation (likely)

**The pair stands as two faces, nothing is stored of the reading, and the body is not refused.** The merge takes a pair only where both faces are shown to lie on one surface (every point of each within ε of the other's carrier, facing one way). A pair not shown so is left as its author or its operation made it. Whether the two surfaces are *two* is asked only by a reader that acts on that, and that reader refuses.

The reason is Ev's ruling of 2026-12-24 on PR 10745: "a finished body is refused at an edge only where its two faces fail to part". For two surfaces of one kind, "tangent along the edge" and "one surface" are the same state, so this pair is that ruling's own case. Each of its three reasons applies unchanged:
- **Nothing about the solid is in doubt.** One face or two, it is the same point set within ε.
- **A cut far from the edge must not spoil the edge.** How far two faces part depends on how wide they are.
- **A refusing test comes back at every scale.**

One other answer is defensible: refuse, with "tighten ε" (answer B below). It follows Ev's PR 4251 ruling on the undecided edge join. I lean against it because PR 10745 is later and rejected exactly its consequences.

## Premise check

1. **The brief asks what to hold of an undecided pair. The flaw is one level up: the at-rest gate asks a question that no body has to answer.** The merge needs "shown one?" in order to act. It needs nothing in order not to act, since leaving two faces moves no geometry. Check 12 (`mergeable_at_rest_errors`) turns the merge's three-way reading into a validity rule.
   - Its in-band arm was never put to Ev. PR 7891's body does not mention it, and `validate.rs` justifies it by analogy to check 11.
   - DESIGN's own sentence does not ask for it: "nothing at rest that a merge or a join would still take". A merge takes a pair "on a Zero verdict between the carriers", and an in-band pair is not one it would take.
2. **Main's acceptance rests on the same false lever twice.** Check 4 also reads these edges as creases by tilt times the farther face's reach (0.058 rad × 2.7 mm = 157ε on the 100-facet cone). By PR 9727's meter, the parting over the narrower face's run, they are not creases at 7.3ε. They stand only because PR 10745 says an edge needs no class. So main's ratified text already holds the cone as "edges that are neither"; only check 12's arm disagrees.
3. **The needle is a different defect.** Five of its six edges have opposed outward normals (interior dihedrals 45° to 74°) and a blade 1.1 to 2.2ε thick. The wedge clause refuses that ("they oppose… its thickness is what is asked"). It is not a maximal-faces question.
4. **Numbers checked** (script: `/tmp/claude-0/s/270476446790/scratchpad/designers/b/num.py`):
   - Cones: far corner 7.33ε, 6.50ε, 9.43ε. Countersinks: 8.37ε, 9.17ε. All match the row.
   - The far corner is 8 × the chord error × cos(slope). The three cones' chord errors are 0.99ε, 0.86ε and 1.20ε, so the refusing class is round shapes faceted about as finely as the tolerance.
   - At ε = 1e-9 a 2 mm cone needs 2,700 to 8,600 facets to land in the gap, which is unnatural. At ε = 1e-6 it is the ordinary case.

## Terms

- **Parting**: for two faces sharing an edge, the greatest stand-off of a point of one from the other's carrier. For planes this is the far corner's distance.
- **Shown one**: both partings decided Zero (`AllZero` each way) and the normals aligned.
- **Shown two**: a known point past Kε (`SomeNonzero`), or two kinds of surface.
- **In band**: neither is shown.

## Answer A (recommended): the pair stands

**At rest, at the end of an operation, and at import, the rule is the same.** The finishing merge glues every pair shown one, reported as today, and leaves the rest. Check 12 refuses only a pair shown one that still stands (`MergeableFacesAtRest`). `MergeDecision::NeighbourCoincidence` and the in-band case of `MergeUndecidedAtRest` cease to exist. Nothing is kept on the edge or the pair: a label would depend on face widths and every trim would have to rewrite it, which is why PR 10745 rejected one.

**Readers, by what each needs:**

| Reader | What it needs | On an in-band pair |
|---|---|---|
| The merge, check 12, the boolean's operand gate (`NonMaximalFaces`) | shown one | Leaves it. The signature is "shown one, or not shown", so it cannot refuse in band. |
| The boolean's glue of two bodies' faces | one or two, since the solid differs (touch, gap or overlap) | Refuses, as today. This is the criterion: in band refuses where the two answers give different solids. |
| Contact records, the census | a Zero to confirm; they read pairs across solids only | Unchanged. No record cites two faces across a shared edge. |
| Naming (`holdings::on_carrier`) | shown one, to say a finished face holds a member face | Unchanged. Authored faces keep their names; a merge on Zero is reported. |
| Fillet, chamfer, any reader that picks convex or concave | a crease, by PR 9727's meter | Refuses, naming the edge and its parting, with both levers: turn it more or make it one face; or tighten ε below parting/K. |
| The edge join | two edges between the same two faces | Not reached. The vertex between the faces has three edges. |
| The edge's description | a curve known in advance (PR 10745: no crossing proof owed) | The line through its two vertices, each within ε of both planes. Not checked in the code; see "Not checked". |
| Export then re-import | one entity per record | Two entities come back as two records and stand. A reading that reprinting moves under ε merges, reported. It never refuses a body that exported. |

**What the author or importer sees.** The cone imports with its 101 faces and no remark. A lint ("nearly one surface") can come later, as PR 10745 left it.

**A later trim that changes the answer.** A face B is tilted 1e-3 rad off its neighbour A and 1 mm wide, at ε = 1e-9: the parting is 1000ε, shown two.
- A pocket leaves a 5 µm strip of B: parting 5ε, and the pair stands. Under answer B that pocket is refused for an edge it never touched.
- A pocket leaves 0.5 µm: parting 0.5ε, and the merge takes the strip into A, moved by at most ε, reported.

**The three bodies:**
- **Cone, 100 facets (7.3ε).** It imports. A fillet of a facet edge refuses with the tighten-ε value (0.73 µm). A boolean whose tool face lies on one facet's plane refuses at the glue: the tool is in band of the next facet.
- **Needle.** Still refused, at its five blade edges, by the wedge clause. Its sixth edge (164°, parting 1.6 and 2.2ε) stands, which does not matter. `a_hair_is_not_held…` then pins the wedge refusal in place of `MergeUndecidedAtRest`.
- **Least comfortable: a wall drawn as (0,0)→(0.05,0)→(0.1,y), extruded.**
  - At y = 2 nm the second wall parts from the first by 2ε. The body holds an edge that no reader can call a crease, silently.
  - At y = 1 nm the parting is about ε, and rounding picks one wall or two. It is the same solid within ε, but the face count and one name differ, and "fillet every vertical edge" refuses on one and not the other.
  - Under answer B the same y refuses everywhere in (1 nm, 10 nm]. The split complex at the ε edge is the real cost of A, and Ev should see it.

**What A leaves possible that it should not.** A pair that is truly one surface but whose reading is loose (a cover wider than its face) stands unmerged. That is harmless to the solid and non-canonical.

**Reversible:** yes. One arm and one error case, nothing stored.

## Answer B: refuse (the branch as it is)

In band refuses at rest, at an operation's end and at import, as one decision with one story, "tighten ε below parting/K".

- **For it.**
  - No rounding ever picks a complex.
  - Every neighbouring pair at rest is shown two.
  - It matches Ev's PR 4251 reasoning: "the only sliver-band bodies at rest are ones whose file is finer than the run". The cone is literally that: faceted to within ε of a true cone.
  - `[verdicts]` as written demands it.
- **Against it.**
  - It refuses sound solids: fine tessellations at a coarse ε, a 5ε crown on a wide face, a polyline typed to 8 or 9 decimals.
  - A trim far from an edge refuses the body.
  - A body valid at 10.01ε can refuse on re-import at 9.99ε.
  - Tier 3 would say "nothing more is asked" of an edge whose normals agree, and then ask more. Under PR 10745 an edge with no class stands between a plane and a cylinder, yet between two planes it would refuse.

## Rejected

- **Main's reading** (tilt times far distance): proves nothing about any point (PR 7948), and is itself width-dependent.
- **A stored "undecided" fact on the pair**: depends on face widths; every trim rewrites it.
- **Snap the pair onto one surface**: moves geometry by up to Kε, against "no snapping".
- **Decide "two" wherever a point is certainly past ε**: gives the same bodies as A and mints a claim that no reader needs.

## Ratified text

**Kept:**
- PR 7948's claims: the merge acts on `AllZero` only.
- "No merge moves geometry past a Zero verdict."
- PR 8299: A removes a refusal class and holds no rounding bound.
- The maximal-faces bullet's own words.
- "Records follow the file… two entities are two records unless healing joins them": keeping what the file states is no guess.

**Contradicted, with replacements:**
- **`[verdicts.consumers]`** files the merge under "structural act… in band refuses" by its test "changes which cells the result has". Add to the lane-choice list: "whether the faces either side of an edge are kept as one face or two, the solid being the same either way". Reword that list's "It makes no cells one" to "It changes no solid and makes no two pieces touch".
- **`[verdicts]`**, "keeps numerical particulars… from making a topological difference". Lane choices already let rounding pick a form. Say "a difference to the solid: the points it holds and which of its pieces touch".
- **`[topology.conventions]`**, maximal faces. Add: "A pair not shown to lie on one surface stands, whether or not its surfaces are shown to be two; a reader that needs them two reads it ([edges])."
- **`[import]`**, healing. Drop "over faces that share no edge" from "Two records that read undecided as one locus… stay two records".

**Shown to disagree with itself:** the tier-3 text "they part at any angle, curvature and width, and nothing more is asked" (PR 10745) against check 12's undecided arm.

**A sibling Ev ruled the other way: check 11's in-band join (PR 4251).** The rule proposed here would reach its "two carriers compared" arm. Its pole arm differs, because chart readers do depend on whether a vertex is the singularity. I would ask it as a separate numbered question and leave it as it is by default.

## Confidence

- Recommendation: likely.
- PR 10745's reasons carry over to pairs of one kind: likely.
- The numbers above: sure.
- The needle stays refused through the wedge's blade arm: likely (see below).
- Check 12's in-band arm was never ruled on by Ev: likely. I read PR 7891's body and Ev's comments on it, not its review threads.

## What the orchestrator needs

**Not checked; no build was run:**
- Whether the cone passes every other gate on the branch once check 12's arm goes. The merge refuses first today, so nothing behind it has been exercised. `topo::injective`'s departure reading still levers at the wedge reach.
- How a plane–plane edge between in-band planes is posed. A closed-form n₁×n₂ loses digits as the angle goes to zero (about 35ε at 1e-7 rad on a 1 m part), so it should be the line through its vertices. If it is not, such an edge refuses under its own decision. That is acceptable but worth a row.

**Sequencing:** the hair must stay refused. That needs the wedge's blade arm (`restfront/open-edge` and `restfront/check4-meter`, whose head says "Main's hair is refused at its edges") to land before or with this. Otherwise the hair passes check 12 with nothing known to catch it.

**Brief:**
- "Also met by the needle" joins two defects; see premise 3.
- The tracker row's "a known point of one face that stands past the band" is right.

**Off the question:**
- `validate.rs`'s doc for check 12 says "Curved pairs are not read", while `unmerged_pairs` reads them by a trial merge on a copy.
- The test `a_cone_and_a_countersink_of_a_hundred_facets_import` exists only on `lever/main-merge-review` (`574820fcf5`), not on the branch as the row's wording suggests.

**Memory:** nothing in this report came from memory, and I found nothing new worth saving.
