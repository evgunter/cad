# Designer A, round 2

**Position.** Two neighbouring faces are two unless one record is shown to hold them; doubt refuses nothing. I move to C on question 2. I hold on 3, with a new and stronger argument, which also answers 4.

A *run* is a chain of neighbouring faces. A record *holds* a run when every cell of it, and each face's own description, is within ε of the record. "Two" means a known point past Kε. Computed bodies are in `/tmp/claude-0/s/270476446790/scratchpad/designers/a/strips.py` and `noise.py`; they model planes only and are not kernel runs.

## 1. A run that no record holds stays as drawn, whole, and refuses nothing
**Sure that it must not refuse; likely that it stays whole.**

- *Reason:* every edge in it is already right to within ε. Leaving all of them prefers no link over another, so it is no guess.
- *Body:* the 300-facet cone. Every pair reads 0.81ε, and both trees refuse it today. B's rule as written ("glues every pair shown one") does not say what happens here, and it cannot glue them all without moving points 3700ε.

## 2. A run links every pair not decided two, and merges whole or not at all
**Likely. I moved.** I had linked on Zero alone. Two facts of C's defeat that, and I reproduced both on cones of 2 mm radius with corners rounded to 0.1 µm:

| facets | faces, linking on Zero | farthest a kept edge must move | faces, C's rule |
|---|---|---|---|
| 260 | 228 | 22.7ε | 260 |
| 270 | 140 | 23.1ε | 270 |
| 280 | 248 | 21.6ε | 280 |

- Under my old rule the rounding of the file picked the faces.
- Moving a face by ε beside a neighbour in band can move their common edge by up to about that neighbour's width. The merge would then fail its own certificate. Beside a neighbour decided two, the shift is at most about a tenth of the width.

*Cost I accept:* a flat top stated on two records stays split if an in-band neighbour runs into it. This is rare, because a pair is in band only where **both** faces are narrow; a wide top reads two against a fine facet. Neighbours already on **one** record always merge, since that moves nothing.

## 3. At rest compare records only; an operation asks only about neighbours it made
These are two claims, and they can be answered apart.

**3a. The check at rest reads no value (likely, near sure).** A check by values can refuse a body that its operation built correctly and is not allowed to merge further. Body, as a roof profile in units of ε:
- A is level at 0 over [0, 1], with a dimple to −0.9 in it. B climbs to 0.5 at 1.5. C runs on from there at slope 0.1 to 80.
- B–C reads 70ε, so it is two. The run {A, dimple, B} is held by A's record and merges. The dimple's vertices are gone.
- The merged face and C now read 8.35ε, in band. C's record holds everything *still present* in that face, to 0.35ε. So B's and C's check says "mergeable" and refuses the body.
- The operation may not take that merge: the dimple it was handed stands 1.30ε off C, and a merge is bounded by what the operands handed over (PR 8544).

Repeating the merge does not cure this, because a finished body does not hold what its operation started from. Comparing records does.

**3b. A pair that an operand already held as two is not asked again (likely).**
- *Re-asking changes a body that nothing touched.* In that example, or in C's ramp, the next operation anywhere on the body would merge the face with C, since its operand is now the merged face. A cut at the far end then alters, and moves by up to ε, faces it never met.
- `[operations.operators]`: a meeting inside an operand "is never changed by an operator above it".
- *Difference:* B's strip trimmed to 0.5 µm at ε = 1e-9. B and C fold it into A; I leave it a face with its own name. Either is right to within ε.
- *Detail:* if a new neighbour joins a run containing old pairs and one record holds it all, the run merges whole, old pairs included.

## 4. One pass is enough
**Likely; it follows from 3a.** C's ramp with its third face ending at 13:

| listed first | after one pass | after repeating |
|---|---|---|
| A | two faces: A+B, C | one face |
| B | two faces: A+B, C | two faces (11.5ε, decided two) |

- One pass gives two faces in either order. Repeating lets the listed order choose how many faces there are, against `[operations.operators]` ("the written order decides only which description a glued face keeps").
- The question arises only because the check at rest reads values. With 3a, whatever the one pass leaves is valid.
- If Ev declines 3a, repetition is needed, and the dimple still refuses.

## What moved me, what did not
- **Moved:** C's noise body and edge shift (question 2).
- **Corrected:** I said main lets the needle through. Main's row expects `LoopTurnUndecided`, as C reports, so on main nothing is lost meanwhile. B's sequencing warning applies only to a branch without that reading.
- **Not moved by "a body's faces would depend on its history" (C, on 3).** True, and I cannot remove it. But a body is the evaluation of its construction, and re-asking depends on history too: on how many operations have run since.
- **Not moved by "a re-import could differ".** It can under every answer. PR 8221 promises geometry and not records.
- **Not moved by "it reverses PR 7891".** That ruling says the check is "exactly what the merge leaves". Comparing records meets that better than values do. What it does lose: a door that forgets to ask about a pair on two records is not caught at rest. The two doors behind that ruling left pairs on **one** record, which are still caught. The value reading stays as a test oracle over new pairs.
- **Did the others answer me?** C answered my Zero links and names the re-asking conflict without resolving it. B's claim that a trim "takes the strip in, moved by at most ε" is right for one operation only.
- **Theirs that I cannot answer:** an isolated pair at exactly ε is one face or two by rounding (B, C). All three positions have this, and Ev should see it.

## The new facts
- **The roof on a narrow bar** (crown 3.5 µm at ε = 1e-6) builds as two faces. It is a trim, so under 3b its crest also survives a bar narrow enough to put it under ε. If B and C merge it there, the crest goes.
- **Spheres** that refuse on both trees for other reasons are not covered by this fork.
- **`one_plane_along`** (RESTFRONT):
  1. Its comment, "whose finished body is asked again", becomes false: nothing asks again, so the certificate must stand alone. In band it already passes, which is right.
  2. It refuses where the planes' angle is decided *zero* over the faces' reach. A pair left standing in an unheld run can be exactly that. By reading only, that would refuse the 300-facet cone at its edges. It should refuse only where the two planes fix no line, such as duplicates of one plane, and otherwise ask that the stored line lie within ε of both. This belongs in the same unit as question 1.

## Text

`[verdicts.consumers]`, after the structural act:
> A **simplification** replaces a description that is already right by a simpler one, and leaves the solid as it was, as a merge of neighbouring faces does. It acts where the simpler one is shown to hold everything it replaces, takes that whole, and otherwise changes nothing. It never refuses for want of an answer.

In the structural act's second bullet, "a class of cells" becomes "a glued class".

`[topology.conventions]`, for the sentence "So every door that can leave a mergeable pair…":
> Two neighbouring faces are one only where an operation showed that one record holds both, and otherwise they are two, whether or not their surfaces were shown to be two. An operation asks this of the faces it makes neighbours, and reads the cells its operands handed it. *Today's means:* it takes each run of neighbours not decided to be two, and merges the run whole where a record worn in it holds it all, always reported.

"The unique complex with maximal faces" loses "unique" for faces, since closeness is not transitive.

`[topology.tiers]`:
> **Maximal faces and maximal edges**: no two neighbours on one record, facing one way, but for the cuts [topology.conventions] keeps, and no joinable vertex. For faces this compares records and reads no value.

`[import]` 3, for the sentence on undecided records:
> Records not shown to be one locus, a set that no one of them holds included, stay as the file states them.

`crates/topo/README.md` follows: `[topo.one-record.refusal]` narrows to glued classes, and "One that cannot be decided refuses too" goes for faces, with its *Not yet* on spline pairs.

## For Ev, and not
**Ev decides:**
1. May neighbouring faces not shown to be one surface stay two in a valid body, runs that no record holds included? (Recommended: yes.)
2. Is that settled by the operation that makes them neighbours, with the check at rest comparing records only? (Recommended: yes. On no: values at rest, a repeated merge, and the dimple body refuses.)

Say beside question 1 that PR 4251 ruled the other way for a joinable vertex, that joins stay as they are, and that a pair at exactly ε can go either way.

**Details, changeable without asking:** how a run is linked; which holding record is kept; old pairs swept into a new run; how the certificate reads a near-flat edge; whether a lint ever remarks on such a pair.

**Landing:** question 1 with the import pass and the certificate in one unit unblocks PR 7948. Question 2 can follow. Until it does, the value check at rest must use the merge's own run rule.

## Confidence
No refusal for doubt: sure. Unheld runs left whole: likely. Linking on "not decided two": likely. Records only at rest: likely, near sure. Asked once: likely; I have not checked that every operation's lineage can name its new pairs. One pass: likely. `one_plane_along` refusing fine cones: unsure, by reading.
