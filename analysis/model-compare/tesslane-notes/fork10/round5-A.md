## For Ev

**1. Met.** We hold the same rule, the same reading of the torus refusal (a defect of one class with the shallow frustum's, not a width), the same value (5 if a thin torus refuses at N = 8, 6 if not), and the same order (both defects cured before N moves). Nothing differs for you to rule on.

**2. The clause: one wording I would sign for both.** It lands in the same PR as the number, with no interim text, as the other designer says. I keep "Stated today" over "One width binds": the code's assertion says which width binds, and a README sentence repeating it would be kept in step by hand. I take the other's defect sentence, without its pointer to a work row, which would go stale when the row closes.

> A lane states a width where a piece wider than it gives a wrong mesh or a refusal the lane cannot cure. A fold the lane cures with a point is a corrected first guess (`[mesh.sizing]`). A refusal some body reaches at every N is a defect of its lane, not a width: a triangle on a rim chord whose third corner lies past the chord folds at any width. Stated today: the walk's quarter turn. A walked cylinder face's triangle lies within one piece, and is wound into its face at a corner a quarter turn or more round from the middle of the opposite side (`trimmed::walk_face`; `[mesh.winding]`).

**3. Question (b), in the other's sentence, which I sign as it stands:** Does a width hold N up only where a wider piece gives a wrong mesh or a refusal its lane cannot cure, and not where some body reaches that refusal at every N? Recommendation: yes.

**4. The cure's design: yes, it is a question for you.** It is a design fork, not a fix with one plain answer.
- It has at least three shapes: do not lay a node past a boundary chord; split the rim chord (shared with the face across, so it goes through the join); or change which third corner the walk takes.
- It spans two lanes, and the first shape changes what the ratified bullet "the lattice keeps clear of the boundary" decides (clearance in the node's own steps against the chord's sagitta).
- So it is weighed by designers first and then put to you. Neither of us has designed it.

**The row: a new one.** It names the class and the cure, and cites the frustum row and, once its instrumented run shows the same site, the thin-torus row as its witnesses. Widening the frustum's row would put a two-lane design under a title about the walk. Which file holds it is a reshuffle, not a question.

## For the orchestrator

- **Do not read one cell as the verdict.** The other designer's decisive cell is tube 0.1 less the box x ≥ 0.5 at N = 8. By my arithmetic that cell probably meshes without the class being absent: the rim arc (240°) and the face's u window (247.5°) both take five pieces there, so the nodes fall near chord ends, where no node is past the chord. The fold needs the two counts to differ, as they did at N = 5 on the traced body (three chords, four columns). The sweep you are running over the box's face is the right instrument. "6" follows only if no cell of the sweep refuses at tube 0.1 or 0.05; my predicted cell is near x = 0.574.
- **A small slip in the other's reply, changing nothing.** "At N = 6: 0.783 against 0.819" uses a 70° chord. On that body the rim takes four chords of 60° and the node at 180° sits on a chord's end. Both readings give no fold.
- **Agreed from the other's list:** re-read the N = 4 join fold on the bored ball against the same test (the folded piece's third corner against its chord's midpoint). It tells whether the join's quarter turn is a second stated width or this class again. It does not change 5.
- **Unchecked by me, as by them:** that rows and columns are laid evenly from the window's start, and what `trimmed::repeat_columns` or the clearance does to the node I predict. I read only the one file this round and ran nothing.
