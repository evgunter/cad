TESSLANE fork 12, designer, on addendum-49.md. (Nothing run; arithmetic marked. Predictions are fixed here before the four measurements land.)

## What this cell is

**It is the principle's second fault, in a form the principle's words do not reach: the words speak of lines, and the fold is made by the row's points.** Sure of the shape from the dump; the mechanism is computed and waits on measurement 3 for confirmation.

- The rim's division point B32 (−315°, on the rim) has a lattice line through it, so "no chord point of a rim stands strictly between two neighbouring lines" is met.
- But the node on that line at the first row would stand at (−315°, 45°), and the section edge's chord point B17 is at (−315.532°, 45°), 0.53° away: inside the lattice's boundary clearance (a sixteenth of a step, 2.8°). So that node is not laid and "the boundary point already there serves". It serves from 0.53° off the line.
- So on the row beside the rim, the points either side of B32's line are B17 at −315.53° and the node at −270°. B32 stands strictly between them, 0.53° in from one. That is the second fault with the row's real points in place of lines.
- *Does 0.53° fold? Computed with the row's inequality* (this is the outer half, so the rim is the side nearer the axis): the triangle is sound only while the offset times tan of half the step is less than the row's rise, which at the first row is 0.707 of the tube. At a 45° step that allows an offset of about 1.7 tube-radii: 0.096° at tube 0.001, 0.96° at 0.01, 9.6° at 0.1. The cell has 0.53° at tube 0.001. It folds, by a wide margin, as measured (40% of the normal); the same gap at tubes 0.1 and 0.05 is far inside the allowance, as measured.
- It is the same family as the one fold round on the split-equator cell (addendum 33: a column present, its node dropped by the clearance, a vertex just off the row). I read that one as a clearance box of the wrong size. This is the general case, and my reading then was too narrow.

**Why a sixteenth meshes it, and why I think it moves the fault, not cures it.** With the division point dropped, the rim's end at −315.573° serves, and the section point at −315.532° is 0.04° from the end's line: inside the 0.096° allowance. That works because the section edge leaves the rim's end almost straight down the tube. It is a property of this cut, not of the rule.

## Predictions for the four measurements

1. *The sweep round a sixteenth, at tube 0.001.* Under the sixteenth: meshes while the gap is under a sixteenth of a step (division point dropped), **refuses in a narrow band just above a sixteenth** (the division point is laid, but its first-row node is still within the clearance of the section point and is dropped, leaving the section point about 2.8° off the line), and meshes again once the gap exceeds a sixteenth by more than the section edge's lean at the first row (about 0.04° here). So a band roughly from 2.81° to 2.85° of gap. Under the fraction: refuses from where the offset passes 0.096° up to that same upper edge. If the sixteenth has no refusing band at all, my mechanism is wrong.
2. *Which tubes, at this gap.* Refuses where 1.7 tube-radii is less than the 0.53° offset: tubes under about 0.0055. So 0.003, 0.001 and 0.0003 refuse; 0.01 meshes; ×100 follows its tube-to-ring ratio. The least gap at which each meshes again is the same upper edge as in 1.
3. *What the fold is made of.* The section edge runs nearly along the tube (its angle changes by about 0.7 tube-radii between the rim and the first row). With the rim's end in place of the division point the triangle's rim corner stands 0.04° outside the row edge's span and is sound: that is what main and the sixteenth build.
4. *The column without the rim's chord point, and the reverse.* Without the rim's point at −315° (the column kept): meshes. With the rim's point and no column: no change, since the node was not laid anyway.

## Does my agreement of addendum 45 stand? No.

I named this exact trigger there: "a piece between 2⁻²⁰ and a sixteenth of a step costing a round or an outcome anywhere on the lane's runs". It fired on a body main meshes. So:

- **A division point beside a line that cannot be dropped is not laid within a sixteenth of the step.** I take that back in.
- **And the sixteenth must be the clearance's own constant, not one of its own.** I argued in addendum 43 for a separate constant, 1/(2N) from the cap, so the rule would not move when `BOUNDARY_CLEARANCE` does. This cell shows the coupling is the mechanism: the division point has to be dropped exactly when the node on its line would be dropped for standing too near the boundary. Two constants that happen to be equal today would come apart when one moves and reopen this. The other designer's first form of the rule, tied to `BOUNDARY_CLEARANCE`, was right for a reason neither of us had.
- The fraction and K stay for two lines neither of which can be dropped; nothing in this cell touches that.

**What I am not sure of, and will not paper over:** a sixteenth closes this cell and, I predict, leaves a thin band beside it; and a cut that leaves the rim at a slant would put the first-row boundary point well off the **end's own** line, which no threshold on division points touches. So the class is: a rim chord point whose line has lost its first-row node to the clearance, the boundary point that serves standing off the line by more than about 1.7 tube-radii. The principle's sentence does not name it. Whether it needs to, or whether the means can close it, waits on 1 and on the cell below.

## Further measurements, as a list to hand over

a. *The slanted cut.* The same thin one-rim torus (tubes 0.001 and 0.01) cut by a plane leaning so the section edge crosses the first row 0.3°, 1° and 2° away in angle from the rim's end, the end far from any division point. Main, the sixteenth, the fraction. Prediction: at tube 0.001 all three offsets refuse under both arms (the fold is on the end's own line); main is the open question and the one that matters, since if main meshes it this is a regression no threshold fixes.
b. *For every fold in this cell and in a:* the three corners, and for the rim corner the nearest point either side of its line on the first row, by kind (node or boundary point) and distance in angle. That is the direct read of the mechanism.
c. *Two candidate cures, as data and not as choices,* on this cell and on a: (i) a first-row node on a rim chord point's line is laid even inside the clearance in the angle (the clearance still applied across the rows); (ii) the edge that displaces that node takes a chord point where it crosses the line. Outcome, rounds, least corner dot.
d. *The ci set under the sixteenth with the clearance's constant* (State 2), outcomes and rounds against main; I expect it clean, as it was.
e. *A count over the ci set and the controls:* rim chord points whose line has no first-row node, with the angle by which the serving boundary point stands off the line, in tube-radii. That says how close ordinary bodies sit to this.

## For the orchestrator
- The `For Ev` cannot say "no measured face is refused that meshes today" until this is closed; the PR stays held, and this is a hold on the design, not on a figure.
- If 1 shows the band and a shows a regression on main, the question for the two designers is no longer a threshold. It is whether the lattice's clearance and the rim's lines can both be kept on a thin face, and I would want both of us shown b before either proposes text.
