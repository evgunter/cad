TESSLANE fork 12, designer, on addendum 23: the README diff. (Read addendum-23.md. Nothing run.)

**First, one thing the diff carries that it should not.** The paragraph from "Which of several points that cannot be told apart gives the one line…" through "…do not depend on the order faces or rims are visited." was agreed in addendum 20 "for the unit's docs and the PR body", not for the README. The sentence already carries its rule ("points the fold read cannot tell apart are laid once, a rim's own end serving on that rim"). Ruling, seam and least coordinate are how the code meets it, so they belong in the unit's docs. **Take it out of the README.**

**1. The count bullet: yes, with the fewest words changed.**
> A rim that a run divides, and each lattice of that run **across the axis it divides**, is counted once, **as the turn over the run's finest step** (the rim-chord rule below), and not edge by edge or face by face.

A lattice still counts its other axis itself. "As the turn over the run's finest step" keeps the bullet's own form (a window over a step), so a reader sees it is the same rule.

**2. The schedule's closing clause: yes, plus five words** so the reader knows the certificate still holds:
> …takes its chord points from that division, **at a step no coarser than this schedule's**, and not from this schedule.

**3. The definition ahead of the sentence: yes.** A definition is not a means, so placing it first leaves the principle first among the rule's sentences.

**4. The origin sentence: keep the limit, and leave the means to the code.** "The run's face of least key" and "the offset its shared rim fixes" are how the code reads one division into each chart. The sentence already says every face "reads that one division in its own chart". What the README must say is the case not claimed, and what happens to it. Replace the sentence with:
> A run whose faces cannot read one division alike (two routes to a face give different offsets) is not divided: its faces keep their lattices' own columns and its rims their own chords.

The draft's "is not divided" left the reader without the consequence. Least key goes in the unit's docs.

**5. The lens order: yes as written.**

**6. The `MAX_ANGULAR_TURNS` clause: one word.** "reads the same width" becomes "**is capped by** the same width", so it says what the width does to the division:
> A run's division is capped by the same width, once for all the rims and lattices it divides.

**Nothing else, I think, is missing or should go.**
- The struck paragraph's lens definition is not lost: the lens-cut paragraph defines the lens inline ("between the chord and its arc").
- The spindle bracket and the pole-guard clause enter today's means only if the measurement or the unit calls for them. They are rightly absent now.

**The one `For Ev`: unchanged, but for one line** that should match item 4. "*One case is not claimed.* A ring of faces that closes on itself with a twist cannot share one division." gains:
> …: its faces keep their own columns and chords, as today.
