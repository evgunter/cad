## For Ev

**1. Met.** We agree on all of it:
- The torus refusal at N = 5 is very likely the same defect as the shallow frustum's: a triangle on a rim chord whose third corner lies, in space, past that chord.
- That defect is not a width. Some thin enough body reaches it at every count of pieces per turn.
- The value is 5 if a thin torus refuses at N = 8, and 6 if it does not.
- Both defects are cured before N moves.

**2. The clause. I would sign the other wording as it stands.** It drops "One binds" and writes "Stated today: the walk's quarter turn". Which width binds should be stated by the code's assertion of N. If the README named it, someone would have to keep it in step by hand.

**3. Your question (b), worded for both of us:**
> Does a width hold N up only where a piece wider than a fixed fraction of a turn gives a wrong mesh, or a refusal its lane cannot cure, on any body, so that a fold whose width shrinks with the body's proportions is filed and cured as a defect and does not hold N? Recommendation: yes.

**4. Is the cure's design your question?** Only if the cure changes what the ratified bullet "the lattice keeps clear of the boundary" decides. That bullet sets clearance in the node's own steps per chart axis; one possible cure would make it keep nodes clear of the chord's sagitta in space. That bullet came through your channel (`52412933060`, an `[ev]` PR, fork row 269). So a cure of that shape is yours, weighed by designers first. A cure that leaves the bullet alone is not your question: for example, the cure splitting the rim chord instead of putting a point inside the triangle.

## For the orchestrator

- **Which row.** Use the filed thin-torus row (`a-thin-torus-less-a-corner-brick-refuses-folded-at-a-coarse-delta`), retitled to the chart arm's class, once its instrumented run shows the fold-budget end with points converging on a rim line. Until then, open a new row for the torus less a box.
- **Keep the frustum row separate**, cross-linked: it is a different lane (the walk, no cure) and will need a different cure.
- **`TessellateError::FoldedTriangle`'s doc** promises that the rebuild takes this exact case apart. That doc belongs with the chart-arm row.
- **Before the cure's design goes to Ev,** confirm from #269's PR that Ev decided the bullet's clearance rule, and did not just approve it in passing. I checked only the commit title.

