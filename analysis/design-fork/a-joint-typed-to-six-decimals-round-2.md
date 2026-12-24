# Round 2: what every designer was shown

All three first reports, and the implementer's reading of the code on the
held head (`…-facts.md`). The same text to each.

All three build the body, take the stored class away as the thing that
decides, and find that `[edges]` (PR 5216) had already decided most of it.
What is still apart:

1. **What check 4 asks near π.** (i) The parting `m` is kept as a reading
   of every edge and legality comes from which side the material lies (B);
   (ii) where the outward normals agree nothing more is asked, and the
   parting is read only where they oppose (A); (iii) one distance between
   the two *faces*, continuous from a smooth joint to a blade (C). Is there
   an input on which these give different verdicts? Which is the
   principle, and which are means?
2. **What the embedding check may then rely on.** The facts file (its last
   part) says that check 7 concedes a first-order rate as zero to the band
   on an edge that check 4 kept as a seam, and that check 4's refusal is
   what protects that today. What is it given instead, and does its
   conclusion still follow?
3. **What lands first.** The final state needs SELECT's units. Main builds
   the typed sketches today, so nothing is broken while PR 10099 is held.
   Is an interim form worth having at all, and if so which: `Intersection`
   that owes incidence only, or `OnPair`? Or does PR 10099 wait, or land
   with its near-π arm taken out?
4. **The bend's sign** where the normals oppose. PR 9727 (approved) says
   unsigned. Is signed right there, and is it part of this question?
5. **Edges of mixed reading** (transverse at some stations, smooth at
   others), and **the sketch's own joint** (`PathJunctionTurn`): part of
   this question, or a consequence, or a question of its own?

For each: your position now, what moved you, and whether your own argument
was answered. Then your recommendation as it now stands, whole, and the
question or questions that you would put to Ev, in as few as will do. An
argument that you can state moves you; the count of who holds what does
not. 100 lines at most. Probes as before.
