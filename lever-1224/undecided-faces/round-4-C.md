# Undecided faces, round 4: position

New computation: `/tmp/claude-0/s/270476446790/scratchpad/designers/c/poly4.py`. It uses 6,000 random folded profiles drawn at the scale of ε, planes only, and is not a kernel run. After each operation a body keeps only the points it has left.

## 1. At rest, compare records only (likely, near sure; held)
- **What decides it:** a merge is a simplification, so a body that lacks one is still right. A check that refuses it refuses a right body.
- **Can a finished body read differently from what the operation read, once runs are closed?**
  - *Through the merge alone, on planes: no.* A face's farthest point from another plane is a corner of its outline, and a merge keeps those corners. Asking of every pair, the model finds 0 such results.
  - *Through the edge join that follows the merge: yes, by reading and arithmetic.* The merge reads its faces before the join runs (`merge_coplanar_faces_staged`). Take a symmetric crown whose tops turn by 0.01 rad, each 99.5ε wide, with an outer corner 0.9ε proud. That corner becomes joinable when the two walls either side of it merge. The merge reads 1.004ε, so nothing holds the pair and it stays. The join drops the corners, leaving 0.995ε. A value check then refuses the operation's own result. The window is narrow (under 1% of the width here), but the body is sound.
- **Strongest case against:** a door that forgets to ask is not caught at rest. That leaves a right body with one face too many, so a test oracle over the edges an operation changed is enough.

## 2. What a later operation asks (likely; moved)
**Rule: read whole closed runs, but merge a run only where every edge inside it has a face that the operation made or changed.** This is the middle answer, tightened, because its words as written do not do what it promises:

| asked about | face count differs by build order | a cut merges two faces it did not cut | farthest a point moved |
|---|---|---|---|
| every pair | 340 | 448 | 1.87ε |
| edges with a changed face, whole runs (as worded) | 339 | **445** | 1.87ε |
| edges with a changed face, linking only those | 541 | 0 | 1.67ε |
| **whole runs, every edge with a changed face** | **360** | **0** | **1.62ε** |
| new neighbours only | 1,768 | 0 | 1.38ε |

- **What decides it:** it removes nearly all the dependence on build order that asking again can remove, and it never merges two faces the operation left alone. In round 3 I treated those two as a trade; they are not.
- **As worded, one changed face carries its whole run,** so untouched faces merge almost as often as when every pair is asked.
- **Linking only the changed edges is worse than it looks.** By reading, a plane cutting across a 300-facet cone would merge a cut facet with its neighbour and leave the rest of the ring. Reading the whole run sees that no record holds it.
- **Strongest body against it:** an unheld crown with one end cut off, whose remainder one record would hold. It stays divided, while the same shape drawn directly is one face. That is valid and less neat: the cut touched one of those faces at most.
- **The half-bars** give 6 and 6, by the rule: the narrow bar trims both tops.
- **Drift over several operations remains.** PR 8544 set the bound per operation, and the tracker row holds the rest.

## The sentence for `docs/DESIGN.md`
> How a finished body's boundary is divided into faces is what its author drew, less what an operation showed to be one surface among the faces it made or changed. Every division right to within ε describes the same solid, so none is a defect.

"The unique complex" gives way. `[intrinsic.absolute]` stands, read as "a verdict is about the extent it was read over": changed cells are a new question, and untouched ones are not asked again. `[intrinsic.contingent]` stands as an aim that no rule here fully meets (340 is the least that asking of every pair leaves).

**Text for `[topology.conventions]`**, replacing my "The operation asks once … does not ask again":
> An operation asks this of the faces it made or changed, reading the cells it was handed, and reports what it merges. It never merges two faces that it left as they were. (Today's means: a run links every pair not decided two, is closed before the merge acts, and merges whole where one record worn in it holds it and each edge inside it has a changed face.)

`[topology.tiers]` is as in my round 3.

## What moved me, and what did not
- **Moved:** the fourth row of the table, and the point that a "two" proved at a trimmed-away point is no verdict about what is left.
- **Not moved by "a second pass takes nothing".** It is true of a pass with no cut before it. The 448 come from a cut that shortens a run.
- **Not moved to values at rest.** Closing the run fixes the merge, but not the join after it.

## Which others I could accept as final
- **New neighbours only:** yes. It is sound, simplest and moves least; it loses on build order.
- **Every pair:** yes, if the check at rest compares records only.

## For Ev, what a user would notice
- **My answer:** a cut that narrows two faces to within ε of one plane may merge them, and says so. Faces the cut did not touch keep their number and names.
- **Every pair asked again:** cutting one end off a very shallow faceted crown can turn the remaining facets into one face, including facets the cut never reached.
- **New neighbours only:** nothing drawn as two faces merges because of a cut, but trimming before or after a union can give 6 faces or 7 for the same solid.

## Confidence
- Records at rest: likely, near sure. The join body is reasoned, not built.
- The tightened rule: likely. The figures compare rules on planes and say nothing of how often real bodies meet this.
- Not checked: that every operation can name the faces it changed, and curved faces. If an operation cannot name them, treat all its faces as changed. That is the every-pair answer for that operation, and still sound.

Neither tree was edited.
