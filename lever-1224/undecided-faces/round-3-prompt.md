# Round 3: undecided faces

All three second reports are in, beside this file: `round-2-A.md`, `round-2-B.md`, `round-2-C.md`. They were written at the same time, so none answers another. Read the two that are not yours in full.

**Agreed by all three**: neighbours not shown to be one stay two and refuse nothing; a set that no one record holds stays as drawn, whole; a merge of neighbours is a *simplification*, a third kind beside the two in `[verdicts.consumers]`; a glue still refuses; PR 4251's joins are left alone.

**Two points are open.** Three bodies bear on them that not everyone has answered.

**1. What links a set.** A and C: pairs not decided two. B: pairs that read Zero.
- *C's rounded cone, built and run.* 255 to 270 facets, corners rounded to 0.1 µm, ε = 1e-6: linking on Zero refuses, `MissInBand` at 1.00 to 1.07ε. Linking on not-two builds them all. A computed the same in the plane: a kept edge has to move up to 23ε.
- *B's split flat top*, with a fine round running into one half of it: linking on not-two leaves two coplanar faces standing.

**2. Whether a later operation asks again, and whether the check at rest reads values.** A and B: asked once, records compared at rest. C: asked again, values read at rest, and the run closed before it acts.
- *C's two half-bars* R and L, whose tops fold by 1e-3 rad, and a narrow bar over which the far corner is 0.5ε. `(R ∪ L) ∩ narrow` and `(R ∩ narrow) ∪ (L ∩ narrow)` are one solid. Asked again, both have 6 faces (run). Asked once, 7 and 6 (reasoned).
- *A's dimple*, in A's second report under 3a: an operation merges a run, and its dimple is gone from the result. By what is left, one record would hold the merged face and the next one as well, but the operation may not take that merge, because the dimple it was handed stands 1.3ε off. A check at rest by values then refuses the operation's own correct result.
- *C's ramp to 13*, and C's counts for a run that is closed before it acts.

**The question beneath the second point** seems to be this: is the way a finished body's boundary is divided into faces a fact of the solid it is, or of how it was made? `docs/DESIGN.md` speaks on both sides: `[intrinsic.contingent]` ("the order things were built"), "the unique complex with maximal faces" in `[topology.conventions]`, and `[intrinsic.absolute]` ("nothing re-asks the question from values"). Say which of them gives way in your answer, and why that one.

**Your answer**, at most 60 lines, complete as it stands:

- your position on each of the two, with your answer to each body above that counts against it. Say of each whether your rule gives a wrong result there, or a result that is only less neat;
- the answer to the question beneath, in one sentence that could stand in `docs/DESIGN.md`;
- what moved you and what did not. Move only on an argument or a fact that you can name;
- for each point, whether it is Ev's to decide or a detail that can change later without asking, and which of the other answers you could accept as a final state even if you would not choose it;
- text for `[verdicts.consumers]`, `[topology.conventions]` and `[topology.tiers]`, only where it differs from your round 2.

Do not guess who wrote which report. Edit nothing in either tree.
