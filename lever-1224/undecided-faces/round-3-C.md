# Undecided faces, round 3: position

Neighbours not shown to be one stay two and refuse nothing. A run that no one record holds stays whole, and a glue still refuses. On the open points:
- **1.** I hold: a run links every pair not decided two. It is a detail.
- **2.** I move: an operation asks once, about the neighbours it makes, and the check at rest compares records only. Closing the run first is then not needed.

New computation: `/tmp/claude-0/s/270476446790/scratchpad/designers/c/poly3.py`. It simulates folded profiles and is not a kernel run. The profiles are drawn at the scale of ε, so its counts compare rules and do not say how often a real body meets this.

## 1. What links a run: pairs not decided two (likely)

- **Rounded cones, 255 to 270 facets.** My rule builds them. Zero links as I built them refuse a valid body, which is a wrong result.
  - *I claimed too much from this.* The miss is only 1.00 to 1.07ε. Import tested "holds" on the faces' planes, and the edges as printed then stood just past ε. A "holds" that also reads every edge and vertex as handed in would probably cure the refusal under Zero links too (reasoned, not built).
  - What remains is that the file's rounding picks the division: 270 facets become about 140 to 148. That is valid and less neat.
- **Split flat top beside a fine round.** My rule leaves two coplanar faces. That is valid and less neat.
  - It is rare: both faces of the linking pair must be narrow, about 10ε over their angle.
  - The report that raised it says PR 7891's blend relies on no such pair standing. No answer now gives the blend that: unheld runs already leave pairs that read Zero. The blend has to take the record as the support, and refuse where it cannot.
- **Why mine:** the simple case, one round finely faceted, comes out as drawn whatever its rounding. The case it loses needs three things at once: a split top, narrow faces and an unheld run.

## 2. Asked once, and records compared at rest

**At rest, compare records (likely, near sure).** All three of us now say a merge is a simplification: a description left unsimplified is still right. So a body cannot be defective for lacking one, and `[verdicts.consumers]` says "only a definite contradiction of what is stored is a defect". Two records that read Zero contradict nothing. My round-2 check broke the principle I had just adopted.

**Do not ask again (likely, narrower).** I simulated 6,000 random profiles, with the run closed before it acts in both columns:

| | asked again | asked once |
|---|---|---|
| `(L ∪ R) ∩ W` and `(L ∩ W) ∪ (R ∩ W)` differ in face count | 340 | 1,768 |
| those two, or the trimmed shape drawn directly, differ | 916 | 2,548 |
| a cut merges two faces, neither of which it cut | 448 | 0 |

- My argument was that asking again frees the division from build order. It only reduces the dependence, because a merge discards what a later question would need.
- The price is that a cut merges and renames faces it never touched. Cutting one end off an unheld run can leave a remainder that one record holds. That is the harm PR 10745 rejected, and I had not seen it in my own rule.

**The bodies:**
- **Two half-bars:** 7 faces and 6 when asked once. Both are valid and right to within ε. Less neat, and the largest cost of this answer.
- **The dimple:** it does *not* defeat a run closed before it acts. The run grows to take C, no record holds it, all six faces stay, and the check agrees (computed). It does defeat a merge that is not closed: 2 faces, then 1. With records at rest neither matters.
- **The ramp to 13:** one pass leaves two faces in either order, and that is valid. The closed run gives one face, which is neater but buys nothing once no check reads values.
- **A pair at exactly ε:** one face or two by rounding, under every answer. Asked once, that can happen only at the operation that makes the pair.

## The question beneath

> How a finished body's boundary is divided into faces is a fact of how it was made: every division that is right to within ε describes the same solid, so an operation decides only the divisions it makes, and none is a defect.

**"The unique complex" gives way**, for faces. Closeness is not transitive, so several divisions of one solid can each be right and maximal, and no rule can name one of them as the solid's. `[intrinsic.absolute]` stands as written, and I withdraw the sentence I proposed adding to it. `[intrinsic.contingent]` keeps its force over every answer about the solid. It does not reach the division, just as listing order already decides which record a merged face keeps.

## What moved me, and what did not

- **Moved:**
  - the simplification principle applied to the check at rest;
  - the 448 merges of faces a cut never touched;
  - the 340 cases where asking again still depends on build order.
- **Not moved by the dimple** as an argument against asking again. The closed run handles it.
- **Not moved by `[operations.operators]`**, "a meeting inside an operand". It concerns solids meeting, not two faces of one solid.
- **What asking once loses:**
  - A door that forgets to ask about two records is no longer caught at rest. Keep the value reading as a test oracle over the edges each operation mints.
  - Every operation must be able to say which edges it minted. Nobody has checked that.

## Whose decision, and what else I could accept

- **Point 1: a detail.** I could accept Zero links as final, if "holds" reads every edge and vertex as handed in. I could not accept them as I built them, since they refuse valid files.
- **Point 2: Ev's.** It changes "exactly what the merge leaves" (PR 7891) and drops "unique". Put the half-bars and the untouched-face merges to Ev side by side.
  - I could accept asking again as final, if the check at rest still compares records only.
  - I would not choose values at rest. If Ev does, the run must be closed before it acts, and the check must be that same computation. Otherwise it refuses correct bodies.
- **Also a detail:** whether old pairs caught in a new run merge with it. I would say yes, whole.

## Text, where it differs from my round 2

- **`[verdicts.consumers]`**: unchanged.
- **`[intrinsic.absolute]`**: no addition.
- **`[topology.conventions]`**: the first sentence loses "the unique complex with maximal faces" for faces and keeps it for edges. Then, for "So every door … always reported":
  > Neighbouring faces are one where the operation that made them neighbours showed that one record they wear holds them, and otherwise they are two, whether or not their surfaces were shown to be two. How the boundary is divided is a fact of how the body was made: every division right to within ε describes the same solid. The operation asks once, of a whole run of neighbours, as it was handed them, and reports what it merges. A later operation that only trims them does not ask again. (Today's means: a run links every pair not decided two.)
- **`[topology.tiers]`**:
  > **Maximal faces and maximal edges**: no two neighbours on one record facing one way, but for the cuts [topology.conventions] keeps, and no joinable vertex. For faces this compares records and reads no value.

## Confidence

- Records only at rest: **likely, near sure**.
- Asked once: **likely**. It trades neatness for leaving untouched faces alone, and Ev may weigh that differently.
- Not-two links: **likely**, and the choice matters less than I said in round 2.
- One pass is enough, given records at rest: **likely**.
- Curved faces, `Interval`, and naming minted edges: **unsure**, not checked.
- Still owed with point 1, by reading: `one_plane_along` must not refuse a kept edge whose planes read Zero but still fix a line.

Neither tree was edited.
