TESSLANE fork 12, designer, on addendum 54. (Read addendum-54.md. Nothing run; one reading inferred.) It confirms the mechanism, and it changes one condition in my answer to 53.

**What it confirms.** The upper edge of the window is the clearance plus the section's lean between the rim and the first row (inferred):
- **Tube 0.001:** the lean is 0.058°, and the window ends just past a sixteenth.
- **Tube 0.01:** the lean is about ten times that, about 0.013 of a step (inferred, since the bow scales with the tube). That puts the edge near 0.075, and 0.076 still folds there, as measured.

So the fold happens exactly while the first-row node on the division line is unlaid. A sixteenth on the end's distance only approximates that, and at tube 0.01 it misses by the lean. That is the proxy failing as both of us expected, and it settles that the cure is the dropped-node rule, not any threshold.

**What it changes.** In 53 I conditioned the rule on "the displacing edge meets the rim *within the clearance* of the line". The tube-0.01 cell at 0.076 of a step is outside that: the node is dropped and the end is 0.076 away, past a sixteenth. My condition would leave it folding. So I drop "within the clearance". The trigger becomes:
> the node beside a rim on the division point's line is left unlaid by the clearance for a point of an edge that meets that rim **without crossing the line**

Then the division point is laid nowhere in the run, and the end serves.
- **The widest gap left** is one step plus the end's distance from the line, which is at most the clearance plus the edge's lean over one row. On these cells that is under 1.08 of a step, within the cap.
- **The third bucket of the count** becomes "non-crossing with that distance above about a quarter of a step", to bound the case where an edge runs a long way along the rim before meeting it.
- **The page's means clause** loses its parenthesis's last words: "…(the boundary clearance leaving it unlaid for a point of an edge that meets that rim without crossing the line) is not laid either, the end serving."
