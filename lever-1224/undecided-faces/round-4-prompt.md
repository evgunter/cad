# Round 4: undecided faces

The third reports are in, beside this file: `round-3-A.md`, `round-3-B.md`, `round-3-C.md`. They crossed: A moved to what C held, and C to what A held. Read the two that are not yours in full.

**Settled, by all three**: a run links every pair not decided two, merges whole or stays whole, and which rule links it is a detail; "the unique complex" goes for faces.

**Open: two things, apart from each other.**

**1. What the check at rest reads.** B and C: records only. A: values, by the same closed computation as the merge, and could accept records.
- B's argument, not answered: a point that proved two faces to be two can vanish inside a merged run, so the finished body can read as in band where the operation read two. Is there such a body once runs are closed? The profile models of A (`a/hist.py`) and C (`c/poly3.py`) can look for one: read the finished body with only the points it has left.
- C's argument: a merge is a simplification, so a body that lacks one is right, and a check at rest that refuses it refuses a right body.

**2. Which pairs a later operation asks about.**
- A: every pair again. B: every edge with a face that the operation made or changed, in whole runs. C: only the pairs that the operation makes neighbours.
- *Build order.* In A's model the face count differs by order in 23% of random profiles when asked once, and 0.4% when asked again. In C's it is 1,768 and 340 of 6,000. Both draw profiles at the scale of ε, so neither says how often a real body meets it.
- *Untouched faces.* In C's model a cut merges two faces, neither of which it cut, in 448 of 6,000 when asked again, and never when asked once. A says that a second pass takes nothing, which is about a pass with no cut before it. What is B's count, when the rule is run by its words?
- *Drift.* A point moves by up to 1.73ε over two operations when asked again, and 1.00ε when asked once (A).

**Your answer**, at most 40 lines, complete:

- your position on 1 and on 2, each with the one argument that decides it, and your answer to the strongest body against it;
- the sentence for `docs/DESIGN.md` on what a body's division into faces is a fact of, as it now stands;
- what moved you and what did not. Move only on an argument or a fact that you can name, and hold where your reasons hold: a split that is well stated is as useful to Ev as an agreement;
- which of the other two answers to 2 you could accept as a final state;
- one line each for Ev: what a user would notice under your answer to 2, and under each of the others.

Do not guess who wrote which report. Edit nothing in either tree.
