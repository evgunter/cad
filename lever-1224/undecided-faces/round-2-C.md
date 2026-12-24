# Neighbouring faces not shown to be one: position after round 2

**Terms.**
- *Far corner*: how far a face's farthest point stands off its neighbour's plane.
- *Zero*: ≤ ε. *In band*: between ε and Kε. *Two*: past Kε.
- A record *holds* a set of faces where every one of their points is within ε of it.

**The rule.** Neighbours merge only where one record they wear is shown to hold them. Otherwise they stay as drawn, the body is valid, nothing is stored of the doubt, and nothing refuses for it. The question is asked of whole *runs*: neighbours linked wherever a pair is *not decided two*. A glue between operands is unchanged: in band refuses, and so does a glued class that no record holds.

**I have now run it.** I patched a scratch copy of PR 7948's tree with check 12's reading off (`/tmp/claude-0/s/270476446790/scratchpad/designers/c/rule.diff`, probe in `pp/`). Run and file ε are 1e-6. The cone is 2 by 5 mm.

| body | branch | link on Zero | link on not-two |
|---|---|---|---|
| cone, 100 or 200 facets | refuses, in band | builds | builds |
| cone, 300 or 400 facets | refuses, `Unheld` | builds | builds |
| the same, corners rounded to 0.1 µm, 255, 258, 262, 266 or 270 facets | refuses (255, 262, 270 run; 258, 266 in round 1) | **refuses, `MissInBand`, 1.00–1.07ε** | **builds** |
| roof ∩ narrow bar, 5ε | refuses | builds, 7 faces | builds, 7 faces |
| cone tip 0.2 by 0.5 mm, 100 facets | refuses, `Unheld` | refuses, in-band vertex containment | same |

So nothing behind the merge stops the ordinary cones. The smallest tip meets another gate, which this ruling does not cure.

## The four points

**1. A set no record holds stays as drawn, whole (sure that it must not refuse).**
- *Body:* the 300-facet cone. If it refuses, 200 facets import and 300 do not.
- *Why whole:* merging part of the set picks which facets go.

**2. Link wherever a pair is not decided two; the run merges whole or not at all (likely, up from my first report).**
- *Body:* the rounded cone in the table. With 0.1 µm of printing noise some pairs fall just under ε and some just over. Linking on Zero cuts the ring into short pieces that a record does hold and merges those. In my simulation 270 facets become 148, chosen by noise, and in the build an edge then misses its description. I infer that link: only the linking rule differs between the two runs.
- Merging each pair shown one has the same fault, and must also choose which pairs come first.
- *Cost:* two exactly coplanar faces in an unheld run stay two. A wide face is decided two from narrow facets unless they turn by under about 10ε over its width (0.6° for a 1 mm face at 1 µm), so this is rare.

**3. Ask again after every operation, and let the check at rest read values (likely).**
- *Body:* two half-bars R and L whose tops fold by 1e-3 rad, and a narrow bar over which the far corner is 0.5ε. Run: `(R ∪ L) ∩ narrow` and `(R ∩ narrow) ∪ (L ∩ narrow)` both give 6 faces.
- Asked once, by reading, the first gives 7: the tops became neighbours while wide. The second gives 6. The face count would follow the order of building, which `[intrinsic.contingent]` rules out ("the order things were built"). `[topology.conventions]` also calls a finished body "the unique complex".
- Asking again needs no record of which pairs are new. A door that forgets to merge is caught at rest.
- *A correction that shrinks this point:* trimming one face to a strip does **not** merge it into a wide neighbour. Both faces must lie within ε of the other's plane, and the wide one does not. A trim brings a merge only where it narrows both to about ε/angle.

**4. One pass is not enough, and plain repetition, my round-1 answer, is wrong (likely).**
- *Body:* the ramp: level over [0,1], up 0.5ε over [1,1.5], level to 13. One pass merges the first two faces. If they land on the first's record, a second pass takes the third, so the check at rest would refuse the merge's own result.
- 4,000 random folded profiles, simulated. *Second pass* is the profiles where a second merge still takes something after one pass. The other two columns are after repeating to the end:

| rule | second pass | face count depends on listing order | farthest a point moved |
|---|---|---|---|
| Zero links | 218 | 154 | 1.68ε |
| not-two links | 63 | 10 | 1.96ε |
| **run closed before acting** | **0** | **0** | **1.0ε** |

- *Closed before acting:* where a record holds the run, its neighbours are read again as if the run already lay on that record, on each record that holds it, and any not decided two joins. When the run stops growing it merges once, with every point read as the operation received it, or stays whole.
- The check at rest is the same computation. An extruded ramp does not show this: the sketch had already made it one face (run).

## What moved me, and what did not

- **Moved, on 4:** the drift past ε and the dependence on order, both computed.
- **Firmer, on 2 and 3:** the rounded cones and the two half-bars, both run.
- **Not moved, on asking once.** Its best argument is `[intrinsic.absolute]`: "nothing re-asks the question from values". I answer it only in part. A verdict here is about an extent, and a trimmed face is a new extent; the edge join is asked again already. But the sentence as written is on that side, so it needs the clause below.
- `[operations.operators]`, "a meeting inside an operand is never changed", is about solids meeting, as its bolt and plate show. It is not about two faces of one solid.
- **I cannot answer:** a cut can rename a face it only narrowed. It is reported, and rare by the correction above. Drift over several operations stays with its own tracker row.
- **Did others answer mine?** The report that links on Zero gives "splitting the class is a guess" as its reason for keeping the class whole. Noise at ε does that splitting, and the report does not treat it. The third report does not treat unheld sets.
- **Taken from the others:** the name *simplification*; the dividing line (an act that cannot be built without the answer refuses, one that only simplifies leaves things alone); and that the needle must stay refused by its blade thickness, so that arm lands before or with this.
- **RESTFRONT, by reading:** `one_plane_along` refuses planes decided one "as far as the two faces reach". The 300-facet cone passes only because that reach is the farther face's run (millimetres), not the facet's width (42 µm). When the planned narrower meter lands it would refuse those edges. An edge kept inside an unmerged run must then be described as the curve known in advance through its vertices. RESTFRONT needs telling.
- **Still refuses, rightly:** a facet stated twice on duplicate planes inside an unheld run. Those two planes fix no edge.

## Text

- **`[verdicts.consumers]`**, a third kind; "one of two kinds" becomes "three":
  > A **simplification** replaces a description that is already right with a simpler one, as a merge of neighbouring faces does. It acts only where one description is shown to hold everything it would replace, and otherwise leaves things as they are. It never refuses for want of an answer, because leaving them is no guess.

  In the structural act's second bullet, "a class of cells" becomes "a class of cells a glue would make one".
- **`[intrinsic.absolute]`**, after its last sentence: "Whether two neighbouring faces can be one is a question about their extents, so an operation that changes the extents asks it again."
- **`[topology.conventions]`**, for "So every door … always reported":
  > Neighbouring faces are one where one record they wear is shown to hold them. Faces not shown to be one stay two, and a reader that needs them to be two asks it. The question is put to a whole run of neighbours, since which part of a run to merge would be a guess. (Today's means: a run links every pair not decided two, and is closed before the merge acts.) Every door that can leave a mergeable run ends with a merge, always reported.
- **`[topology.tiers]`**: "**Maximal faces and maximal edges**: nothing at rest that a merge or a join would still take ([topology.conventions]). A run the merge leaves is no defect."
- **`[import]`** 3: "Two records that read *undecided* as one locus, and a set of records that no one of them holds, stay as the file states them." This replaces the bullet limited to faces that share no edge. Import's own pass must read the same runs as the merge.
- In `crates/topo/README.md`, drop "One that cannot be decided refuses too" for faces, and the *Not yet* that would refuse undecided spline pairs.

## What Ev decides

1. **May neighbouring faces not shown to be one stay two in a valid body, including a run no record holds?** Recommend yes. It narrows PR 8544's refusal to glues.
2. **May a cut that narrows two faces to within ε of one plane merge them?** Recommend yes. That is PR 7891 as built, so it needs an answer only if asking once is preferred.

Tell Ev that PR 4251 (an undecided joinable vertex refuses) points the other way and is left alone. **Details that can change later without asking:** how runs link, how they close, which holding record is kept, and wording. No stored form changes.

## Confidence

- Undecided neighbours must not refuse the body: **sure**.
- Unheld sets stay: **sure** that they must not refuse, **likely** that they stay whole.
- Not-two links: **likely**. Built and run on planes only; import linked every pair of records, not only neighbours.
- Asking again: **likely**. The 7-face result of asking once is reasoned, not built.
- Closing the run first: **likely**. Simulated on folded profiles only, not built.
- Curved neighbours and the `Interval` scalar: **unsure**, not run.

Neither tree was edited.
