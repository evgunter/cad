# Corners fork, round 5: B

**I accept one fact: the side, its direction in space, and its part.** My two objections were to a side with no direction and to "within ε over the part" standing in for the question's proof. A's version now has the direction and leaves the proof to the question, whose step 4 (`tied_parted`) and `lens_parts` read the bends themselves toward the given direction. A stored "curvatures apart" would gate that proof and add nothing.

**I looked for a pair where the curvatures' own direction would serve and the known point's would not, and found no natural one.** For two arcs in one plane the directions are the same. For edges in space they differ by about the part's length times the relative change of curvature, which the question's strict sign tolerates. Only a pair whose offset turns by nearly a right angle or more before it clears the band could fail, which is the ellipse's kind. It refuses, and is never passed wrongly, since the question proves its bends either way (likely; reasoned from the code, not run).

**Text.** A's sentence is right, but it follows "Two things are not decided again over a cell", so it should say which part is not:
> "That the two curvatures are apart is tier 3's fact at an end. At a tied vertex tier 3's fact is the side, its direction and its part: the question does not decide that side again, and reads the bends over its own cells against it."

In item 3, my change 11 goes with the second fact. End the sentence at "read off the two edges themselves, and kept with its direction and the part it was read over".

**For the unit, to check:** `arm` does two jobs in `tied_parted`. The slopes must read level at it (step 3), and the bends' sagitta must read past the band at it (step 4). The part's length has to serve both, so the known point may need to be farther out than the first one past the band.

Agreed on the rest; nothing separates us.

