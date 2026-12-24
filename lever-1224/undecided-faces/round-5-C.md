# Undecided faces, round 5: position

**I recommend the middle rule (likely; held):** read and close the whole run, and merge it only where every edge inside it has a face that the operation made or changed.

**What decides it:** it keeps nearly all that asking again gains on build order (360 against 340, where asking once gives 1,768), and a cut never merges two faces that it left alone. It costs one more condition on the merge, and each operation must be able to say which faces it changed.

**On meeting the ε edge again.** The argument is sound against asking about every pair. Little of it reaches this rule:
- *Distant edits:* two untouched faces are never merged. A run mixing touched and untouched pairs is read but left whole.
- *Placement:* moving a body changes no face's extent, so it must count as changing none, and it asks nothing. The rule should say so.
- *Rounding:* a trimmed face's pairs are read again. If the corners that set the reading are still there, on the same records and in the same frame, the reading is the same number. If they are gone, it is a new question. What remains is a pair within rounding of ε that is edited after being placed in another frame. That window is a tiny fraction of ε, and either result is right and reported.
- *I grant the rest:* asked once, a pair meets the edge exactly once and is safest here. A trimmed face can still be merged and renamed, and points can move by up to ε again in each such operation.

**The other two as a final state:** I could sign both, with records compared at rest.
- *Asked once* is my second choice: simplest and moves least. It loses on build order. If operations prove unable to name the faces they changed, but can name the edges they minted, I would take it.
- *Asked again* is my third: sound, but a cut can rename faces it never reached.

**The sentence for `docs/DESIGN.md`** is unchanged from my round 4:
> How a finished body's boundary is divided into faces is what its author drew, less what an operation showed to be one surface among the faces it made or changed. Every division right to within ε describes the same solid, so none is a defect.

To my round-4 text for `[topology.conventions]` I add: "Placing a body changes none of its faces."

**Confidence.** The counts are from plane profile models and not from the kernel. The answer on rounding is by reasoning. All three rules give right solids, so this is a preference for Ev to weigh: stable names against independence from build order. Neither tree was edited.
