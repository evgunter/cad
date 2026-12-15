TESSLANE fork 12, designer B, on addendum 69. (Read addendum-69.md, question-v12.md and readme-v15.diff @ 89c0f55646 only. Nothing run.)

The trace settles the ε cell for me: the body differs and the division's lines do not, so it is the boolean's, and the question says so correctly.

**1. question-v12.md: yes, with two exact edits.** Every other sentence I take as mine.

- In "One sentence more", the hazard is stated as certain, and on a thick tube it does not fold (40 records on the controls, none folded). Replace
  > and the rim's own point on the line is left with nothing under it: a fold, on a face that meets every clause of the sentence above.

  with
  > and the rim's own point on the line is left with nothing under it. On a thin tube that is a fold, on a face that meets every clause of the sentence above.

- In "What it does not claim", the slanted cut is described by something not measured: nothing in the implementer's report says the cut edge crosses a division line there (no division point is near the end, and the folds are section points between the rim and the first row). Replace
  > A thin torus tube cut on a slant, so that the cut edge crosses the division's lines, refuses

  with
  > A thin torus tube cut on a slant, so that the cut edge moves along the turn between the rim and the first row of the lattice, refuses

**2. readme-v15.diff: yes, with two exact edits. Your debt line is fine as written.**

- Your pointer in the division paragraph says the clearance "gives up" a division point. The clearance gives up nodes; the means beside it declines the point, and only sometimes. The pointer is also the only place that can say the decline is run-wide, which the clearance's sentence does not. Replace
  > a division point the boundary clearance gives up (below) is not laid either, the end serving;

  with
  > a division point that the clearance's means (below) does not lay is laid on no rim and no face of the run, the rim's end serving;

- In the clearance bullet, the new sentences are inserted before "A triangle that joins the boundary to a node then reaches `1 + BOUNDARY_CLEARANCE` steps". That "then" now follows the decline, where the reach is not `1 + BOUNDARY_CLEARANCE` (1/16) but the piece left: 1.076 steps measured, up to the sizing's bound. Put the reach sentence back directly after "the boundary point already there serves.", put the two new sentences after it, and end them with:
  > Where a division point is not laid, the reach there is the piece left, which the same condition holds within the sizing's bound.

  Before the PR, have the implementer say what in the code consumes "the bound for a boundary run is a function of that reach", and whether it assumes 1 + 1/16. If it does, that is a finding for the unit. At fine δ the rule has not fired, so nothing measured depends on it.

**3. The tracker rows should also carry:**
- How condition (c) is computed today (the rim's sag step for δ before any ceiling, with the angular cap), and that the wide trigger without it passed the cap by 0.056 of a step at c 0.8. That is the evidence (c) is needed.
- The middle-row shape (tube 0.01, the end 0.076 of a step away) as the one cell of its kind, with its corners. The rule covers it, but one cell is thin evidence.
- A row for the boolean, not this fork: on one-rim r 0.1 c 0.95 the fitted section curves differ at each ε, cause not traced. The question names the cell; the row is where the cause gets found.
- For the unit: the probe runs the first attempt as a separate pass on every run ("pass 1 doubles the run time"). The question promises a second meshing only where the rule fires, so the unit has to keep the first attempt's mesh when nothing is declined, and the row should hold the measured time.
- With the two-rim thin body, the exact boolean refusal that stops it being built, so whoever lifts that refusal knows to run cases 1 and 3 there.
