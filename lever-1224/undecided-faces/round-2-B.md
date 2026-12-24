# Designer B, round 2: position as it stands

**Summary.** Neighbouring faces not shown to be one surface stay two, the body is valid, and nothing is stored. I now add three things: a set no record holds stays whole (point 1), sets are linked by Zero pairs only (point 2), and the question is asked once, by the operation that makes the faces neighbours, with the check at rest comparing records (point 3). I moved on 1 and 3 and on the unit of 2. I checked the ramp's arithmetic and the quoted clauses; I ran no kernel build.

## 1. A set of neighbours that no one record holds: it stays as drawn, whole (sure)

I did not treat it in round 1; I only cited the ratified "refuses with the class's lever". Two things moved me:
- **The measurement in both other reports**: 300 and 400 facets refuse `Unheld` on main and on the branch. Curing only the in-band pair moves the refusal to finer facets.
- **My own criterion**: in band refuses only where the two answers give different solids. Leaving a whole set unmerged moves nothing and drops no link in favour of another, so it is no guess.

A glued class of two operands' faces that no record holds still refuses, because there the solid differs.

## 2. What links a set: pairs that read Zero (likely)

A set is the faces chained by Zero pairs. It merges where one record worn in it holds every cell, and otherwise stays whole. I drop my round-1 wording "each pair shown one is merged", since pair verdicts never compose (`[verdicts.closeness]`).

**The body that separates the two rules.** A flat top split into two exactly coplanar faces on two records, with a fine faceted round (pairs in band) running into one of them.
- Zero links: the top merges and the round stays.
- Links through in-band pairs: the run is the top plus the round, no record holds it, and the top stays split. Two faces shown to be one plane then stand at rest because of a neighbour that neither touches as a surface. That neighbour could be one chamfer facet.

**The three arguments for in-band linking, and my answers:**
- *Moving a face beside an undecided neighbour spoils their edge.* This is real, but it concerns what "holds" means. A record holds a set only if the edges it re-describes stay within ε of their vertices. The shift is ε/sin θ for any shallow neighbour, including one decided two, so linking through the band does not cure it. A correct "holds" does, and `one_plane_along` already carries the in-band edge.
- *Order decides* (the ramp ending at 8). The same rule has the same defect at 13, as its author says. So it is the kept-record rule's defect, not the linking's.
- *Rounding picks the faces* (270 noisy facets leave 148). I cannot fully answer this. Zero linking merges small held chains chosen by noise, so a noisy fine round has fewer faces than a clean one. Every result is the same solid within ε. In-band linking has the same sensitivity at Kε, coupled to distant faces (the split top merges or not as a facet's parting crosses 10ε).

## 3. When it is asked: once, and the check at rest compares records (likely)

I move from "asked after every operation". Three named reasons:
- **The ramp ending at 13** (checked: A–B 1ε, B–C 11.5ε, and the merged face on A's record against C 0.5ε). The merge's own output is mergeable by value. So a value-reading check at rest refuses what the merge leaves, and "exactly what the merge leaves" is not a fixed point while closeness is not transitive.
- **PR 10745's second reason applies to me.** Under re-asking, a trim far from an edge deletes that edge and renames its faces. That is the same dependence on face width I used against refusing.
- **Ratified text I verified says so.**
  - `[intrinsic.absolute]`: "topology is decided once, by a verdict… nothing re-asks the question from values".
  - `[coincidence.door]`: "Two distinct records at rest are two surfaces."
  - `[operations.operators]`: "A meeting inside an operand is never changed by an operator above it."
  - `[topology.tiers]`: "An op answers only for what it made."

**Who asks.** The operation that mints an edge asks of the faces across it. Import asks of every edge.

**What did not move me.** The value check's one merit is that it catches a door that forgets to ask (PR 4251's 344 bodies). Here a forgotten pair is two records on a correct solid, so nothing is wrong with the body. Keep the value reading as a test oracle over edges an operation minted.

**The cost.** Face count depends on history: a strip trimmed to 0.5ε of its neighbour stays a face. A re-import asks afresh and may return fewer faces of the same solid.

## 4. One pass is enough, given 3 (likely)

The merge reads the cells and records the operation was handed (`[verdicts.closeness]`: "never what an earlier act of it left"). It forms the sets once and merges the held ones. Nothing re-reads values afterwards, so the ramp at 13 ends as two faces on two records and is valid. Which record is kept can still decide one face or two (the ramp at 8, with B kept). That is member order, a detail.

If 3 is refused, one pass is not enough. The merge must then repeat until it takes nothing, each pass bounded against the handed descriptions.

## Did the others answer my arguments?

- **Answered and accepted:** the unheld set; ask once.
- **Agreed by all:** the ε knife edge. Rounding picks one face or two only at the creating operation.
- **Not answered by the in-band linking report:** that its rule leaves a pair shown one standing at rest. PR 7891's ruling 1 has the blend rely on no such pair existing.
- **Theirs that I cannot answer:** the noisy round, above.

## Ratified text as I would write it

- **`[verdicts.consumers]`**, after the structural act: "A **simplification** replaces a description that is already right by a simpler one, as a merge of neighbouring faces does. The solid is the same either way, so it acts where a set chained by Zero pairs is held by one record it wears, and otherwise leaves the set whole. It never refuses for want of an answer." In the class sentence above it, "a class of cells" becomes "a glued class".
- **`[topology.conventions]`**, Maximal faces: "Two faces that share an edge are one only where an operation decided that one record holds both to within ε. The operation that makes faces neighbours asks, once, and ends with the merge of what it decided, always reported. Everything else stays two, and a later operation that only trims them does not ask again."
- **`[topology.tiers]`**: "**Maximal faces**: no two neighbours wear one record facing one way, but for the cuts [topology.conventions] keeps. Today's means compares records and reads no value."
- **`[import]`** step 3: "Records not shown to be one locus, and a set that no one record holds, stay as the file states them."

## What Ev decides, and what is detail

**Ev decides:**
1. May neighbouring faces not shown to be one surface stay two in a valid body, with a set no record holds staying whole? This changes `[verdicts.consumers]` and `[import]`.
2. Is maximal faces asked once by the operation that makes the neighbours, and checked at rest by record? This changes PR 7891's "exactly what the merge leaves". On no, the check reads values and the merge repeats to a fixed point.

**To name to Ev, not ask:** PR 4251 points the other way for the in-band join. I would leave joins as they are.

**Detail, changeable later without asking:**
- Zero linking versus in-band linking. Both give the same solids and nothing is stored; I would log the choice.
- Which record is kept.
- The edge's selector form.
- Any lint.

## Confidence and sequencing

- 1: sure. 2: likely, weakest on the noisy round. 3: likely. 4: likely, by reading only.
- **Not checked:** that every one-input operation can say which edges it minted.
- **Sequencing still open:** the needle must stay refused by the blade rule, or by main's loop-turn refusal, before the undecided arm goes.
