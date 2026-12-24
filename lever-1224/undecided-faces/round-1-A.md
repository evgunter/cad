# Two neighbouring faces decided to lie neither on one surface nor on two

## Recommendation

**Two neighbouring faces are two unless something decided them one. "Undecided" is not a state of a body, and no body refuses for it.** (likely; sure that an in-band pair must not refuse the body)

Merging is the only act that needs an answer, and it needs one particular answer: a proof that one surface holds both faces to within ε. Without that proof the faces stay as described. The description they already have is right, and nothing is guessed, moved or in doubt. The rule has three parts, and each can be answered separately:

1. **In band, the faces stay two.** This holds at rest, at the end of an operation, and at import.
2. **A run of neighbours that no one surface holds stays apart, whole.** Today it refuses (`ClassUnheld`; at import, `Unheld`). Without this part, part 1 only moves the refusal to finer facets (measured below).
3. **The question is asked once, by the operation that makes the two faces neighbours.** The answer is carried by the surface records: one record means one surface, two records mean two. At rest nobody re-reads it from values, so a later cut cannot reopen it.

Terms:
- **Record**: the stored surface that a face wears.
- **Neighbours**: two faces sharing an edge.
- **Far corner**: how far a face's farthest point stands off its neighbour's *plane*.
- **Class**: the faces that pairwise Zeros chain together. A record **holds** a class if every cell that would move is within ε of it.

## Corrections to the premise

I built probes against both trees at ε = 1e-6 (`/tmp/claude-0/s/270476446790/scratchpad/designers/a/p_main/src/main.rs`, and the same file under `p_fac`).

**A. The refusing range has no lower end, and main refuses part of it.** The issue says the gap is "wherever that lies between ε and Kε". Below ε each pair reads Zero, the whole ring becomes one class, and no plane holds it. Cone of radius 2 mm, height 5 mm:

| facets | far corner | main | PR 7948's branch |
|---|---|---|---|
| 60 | 20ε | imports | imports |
| 100, 200, 260 | 7.3ε, 1.8ε, 1.08ε | imports | refuses, `NeighbourCoincidence` |
| 300, 400 | 0.81ε, 0.46ε | **refuses, `Unheld`** | refuses, `Unheld` |

Answering only the in-band case would let 260 facets in and keep 300 out.

**B. The branch also refuses operations on bodies it accepts.** A cone of 240 facets, radius 20 mm, imports on both trees. Cut square to its axis, keeping the tip:

| tip radius | far corner | main | branch |
|---|---|---|---|
| 10 mm | 6.4ε | cuts; re-imports | the cut refuses (in band) |
| 2 mm | 1.27ε | cuts; re-imports | the cut refuses (in band) |
| 1.4 mm | 0.89ε | cuts; **its export does not re-import** (`Unheld`) | the cut refuses (`ClassUnheld`) |

The last row on main contradicts `[tolerance.boundary]` ("a file the kernel exports from a finished body imports").

**C. The body is not in doubt.** Neighbouring facets of the 100-facet cone meet at 0.058 rad (3.3°). A facet's far corner is 126ε from the neighbouring *face*. The 7.3ε is its distance to that face's plane continued past the edge, which is no part of the body.

**D. The deeper flaw.** One reading serves two questions: "may I merge these?", which needs a proof of Zero, and "is this body valid?", which does not depend on it. Tier 3's check 12 is the merge run again as a validity test, so whatever the merge cannot prove became a defect of the body.

## Why it is right

- **It is PR 10745's rule one dimension up** (Ev, 2026-12-24: an edge stands when nobody can tell crease from tangency). The same reasons hold: nothing about the solid is in doubt, only an operation that uses the answer needs it, and a cut must not spoil what it does not touch.
- **Ev has accepted the same answer for faces that share no edge** (PR 8221): an undecided pair "stays two records", because nothing is built on that reading. Sharing an edge does not change this. The edge needs its two surfaces to fix a curve, and its own certificate reads that.
- **It gives check 12 no tolerance.** "No two neighbours on one record facing one way" is a comparison of keys, so it cannot be undecided.
- **A cut or a parameter change that only trims faces cannot rename them.**

**What it leaves possible.** At the operation that first makes two faces neighbours, a far corner near exactly ε may merge or not according to rounding. No refusal then separates "merged" from "two". Today's refusal exists to prevent that, and this is the strongest argument against me. I accept it for three reasons:
- Both results are the same solid to within ε.
- The flip is a named predicate's, so `[identity]` can report it.
- Refusing does not remove a threshold. It moves it to Kε and puts ordinary bodies on the wrong side.

## Every reader of the answer

| Reader | What it needs | Under this answer |
|---|---|---|
| **Merge ending an operation or import** | a proof of Zero over the class | reads only pairs this operation made neighbours; Zero and held: one record, merged; otherwise two |
| **Tier 3, check 12** | nothing from values | keys only; `MergeUndecidedAtRest` goes; `MergeableFacesAtRest` means one record, one facing, unmerged (period cuts and recorded curved skips stay exempt) |
| **Boolean glue** (operands' faces meeting over an area) | which cells the result has | **unchanged: in band refuses, and an unheld glued class refuses**; keeping both could leave a sliver or a double wall, a different solid |
| **Neighbour links attached to a glued class** | nothing | taken whole if one record holds all; otherwise the glue acts alone |
| **Contact records, census, `⊔`** | whether two solids' faces touch | unchanged; they read faces that share no edge |
| **Edge join** | the same two faces on both sides of a vertex | unaffected: a kept edge has its own face pair, so its ends are not joinable |
| **Edge description and certificate** | a curve the two surfaces fix | two records: their intersection (`[topo.one-record.rest]`); refuses only where they fix none |
| **Fillet, offset, shell** | crease, tangency or one support | the record is the support (PR 7891, ruling 2); an undecided crease refuses there |
| **Raw-operand gate** (`gate_maximal_faces`) | what check 12 reads | the same key comparison |
| **Which member face a result holds** (`holdings`) | whether one face lies under another | unchanged; it asks across bodies |
| **Names** | which cells descend from which | each face stays *Carried*; it becomes *Merged* only at the operation that decided it |
| **Import, before the build** | whether two file entities are one surface | an unheld set stays as the file states it |
| **Re-import of an export** | the body to within ε | holds; pairs are asked afresh, so a held run may come back as one face (PR 8221 already promises geometry and not records) |
| **`Interval` lane** | the same cells across the box | a merge needs Zero over the whole box, else it subdivides; staying two claims nothing (likely) |
| **Coincidence lint** | coincidences acted on | a pair left two is none, so no finding |

The dividing line: **an act that cannot be built without the answer refuses; an act that only simplifies leaves things as they are.**

## What people see

- **Importer or author**: the body, with the faces they stated, and no message.
- **A cut that trims facets**: it works, and the facets stay facets.
- **An operation that needs the answer** (a slab laid on two facets 3ε out of plane, a fillet across them): it refuses, names the two faces, and offers to move them or tighten ε. By reading, not run.

## The bodies

- **Cone, 100 facets**: every pair in band; stays 101 faces. With 300 facets every pair is Zero and the class unheld; stays 301.
- **The needle (`topo/props.rs`)**: still refused by the ratified text, for a truer reason. Two of its four corners are within 1.2ε of the opposite *face*. Along its long edges the faces meet at 45° to 74° over runs of 1.2ε to 3.2ε, so they never part past the band. That is the wedge rule (`[topology.tiers]`) and the embedding question. *Until check 4 reads the wedge at the shorter run* (`work/restfront/check-4-levers-a-wedge-at-the-farther-faces-run-…`), I expect the needle to pass, as on main. It is a real sliver, so land that row with this or mark the gap.
- **The regular tetrahedron 10ε wide**: kept. Its blade is 11.5ε thick.
- **My least comfortable body: the 1.4 mm tip cut from the 240-facet cone.** Every pair is within ε of one plane, yet it stays 240 facets, while a smaller held group typed directly would merge. So two routes to one solid can differ in face count. I accept that: the first author stated facets, and nothing decided otherwise.
- **A worse one, which still refuses**: the 300-facet cone with each facet stated as two faces on two duplicate `PLANE`s. The class is unheld, so the duplicates stay two, and two copies of one plane fix no edge between them. The refusal is the edge's own and names the right thing. Splitting the class into "really equal" parts is the guess `[topo.one-record.refusal]` warns of.

## Ratified text

**Kept, and supporting this:**
- `[coincidence.door]`: "Two distinct records at rest are two surfaces."
- `[topo.one-record.rest]`: "No value is read."
- `[intrinsic.absolute]`: topology is decided once, and "nothing re-asks the question from values".
- `[operations.operators]`: a meeting inside an operand "is never changed by an operator above it". Today's end-of-operation merge breaks this when a trim turns a pair Zero.
- `[topology.census]`: cells are read "never between the infinite lines or planes they lie on".

**Text that disagrees with itself:** the clauses above against check 12's reading of values; and `[verdicts.consumers]`, which ends "At rest, only a definite contradiction of what is stored is a defect", against "one that cannot be decided refuses too" (`crates/topo/README.md`).

**Provenance.** Ev approved that tier 3 checks maximal faces, meaning "exactly what `merge_coplanar_faces` leaves" (PR 7891). In what I read of that PR, an undecided pair was not put to Ev. The code justifies refusing it "as check 11's band arm is", by analogy with PR 4251. I read 7891's body only in part and the clone is shallow, so check before saying so.

**Proposed text:**

- `[topology.conventions]`, *Maximal faces and maximal edges*, replacing "So every door … always reported":
  > Two faces that share an edge are one only where an operation decided that one surface holds both to within ε, and they then wear one record. Everything else stays two faces, undecided pairs included: they are described as they are, and nothing about the solid waits on the answer. The operation that makes two faces neighbours asks, once, and ends with a merge of what it decided, always reported. A later operation that only trims them does not ask again.
- `[topology.tiers]`: "**Maximal faces**: no two neighbours on one record and one side of it, but for the cuts [topology.conventions] keeps. This compares records and reads no value."
- `[verdicts.consumers]`, a third kind after the structural act:
  > A **simplification** replaces a description that is already right by a simpler one, as a merge of neighbouring faces does. It acts on Zero, over a class that one description holds, and otherwise changes nothing. It never refuses for want of an answer.

  In the structural act's second bullet, "the act refuses" becomes "a glue refuses".
- `[topo.one-record.refusal]`: narrow to glued classes, and add: "A class linked only by shared edges stays as it is, whole. That drops no link in favour of another, so it is no guess."
- `[import]` step 3: "Records that read undecided as one locus, and a set that no one record holds, stay as the file states them."
- `crates/topo/README.md`, "No joinable vertex, and no mergeable faces": drop "One that cannot be decided refuses too" for faces, and the *Not yet* that would make undecided spline pairs refuse. They pass today, which becomes the rule.

**Left alone:** PR 4251's ruling that an undecided *joinable vertex* refuses. Its case is a vertex near a chart's pole, where another tier 3 promise needs the answer. The same argument may reach its arm that compares two carriers. File that; do not fold it in.

## Alternatives

1. **Refuse (the branch as it is).** Coherent: no face count ever turns on rounding. Lost: it refuses ordinary bodies at every ε, and a cut on a sound body refuses because of faces it only shortened.
2. **Keep main's reading** (tilt × far distance past Kε means two). It gets most of these bodies right for an untrue reason: PR 7948 shows it proves nothing. It also leaves 300 facets refused at import.
3. **Parts 1 and 2 without 3: re-ask every neighbour after every operation.** The closest rival. It builds the same solids and needs no lineage. Lost: a trim silently merges and renames an operand's faces, against `[operations.operators]`, and each re-merge may move a region by up to ε again (`work/topo/cross-operation-drift-…`). It is the easy fallback, since moving from it to part 3 later changes face counts only.
4. **Store "undecided" on the edge.** Lost as PR 10745's label did: it depends on how wide the faces are, so every trim would rewrite it, and no reader needs it.
5. **Merge up to Kε.** Moves geometry past ε. Out.
6. **Decide "two" by the dihedral angle or the face-to-face distance.** This calls the cone's pairs definite. Lost: it adds a second reading to answer a question nobody needs answered, with a band of its own.

## Confidence

- In-band neighbours must not refuse the body: **sure**.
- Part 2 is needed with part 1: **sure** (measured). That the whole class stays apart: **likely**.
- Part 3: **likely**. I did not check that every one-input operation's lineage can say which pairs are new; split and the booleans keep one.
- The needle refuses by the wedge rule as ratified: **sure** of the arithmetic, **likely** of the reading.
- Reversibility: easy. No stored form changes.

## For the orchestrator

- **PR 7948 can land once parts 1 and 2 are in; part 3 can follow.** With part 1 alone the 240-facet cone's 1.4 mm cut would still refuse, which main allows.
- **The tracker row needs correcting**: its gap sentence (A), and the operations that newly refuse (B).
- **This should also settle** `work/importgate/a-kernel-built-staircase-of-sub-eps-steps-does-not-re-import.md`: that unheld set stays four records.
- **Off the question, by reading**: once a merge no longer reports an undecided pair, nothing at rest catches a door that forgets to ask about a pair it made. Keep the value reading as a test oracle over new pairs, not as a gate.
- **Not checked**: curved neighbours (I expect the same rule), the sketch's own joint verdict, which decides runs in 2-D and refuses folds of 0.8 to 4.9ε (`work/importgate/an-extruded-prism-folded-…`), and other values of ε. The sketch's is the same question one dimension down and deserves its own row.
- I edited nothing in either tree and deleted my build output.
