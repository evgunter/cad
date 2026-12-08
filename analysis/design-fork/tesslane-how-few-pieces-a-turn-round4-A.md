## For Ev

**Position: the rule needs one more clause, the expected value stays 5 (likely, less firmly than before), and the number should not move until one measurement is in.** All of this is by reading and hand arithmetic; I ran nothing.

**1. What moves me, and what does not.**
- I was wrong in round 1 on a point both of us then built on: the N = 5 refusal is not the bored ball and not the test switch. A torus less a box refuses naturally at N = 5.
- The rule as worded does not stand. "A refusal the lane cannot cure" admits this torus, and it equally admits the shallow frustum that refuses at N = 8. The frustum shows what is missing: a fold whose width shrinks with the body's proportions is reached at every N, so no count cures it.
- Not moved: the walked cylinder's quarter turn (trace 2 confirms it), and that a fold a lane cures with a point is a corrected first guess.

**2. The torus refusal is a defect of where the lattice lays a node and of the cure, not a width (likely).**
- The mechanism, computed from the trace's chart points: the rim side is a chord of the tube's top circle, 80° wide. At its middle the chord runs at radius cos 40° = 0.766. The lattice node below it (v = 150°) sits at radius 1 − 0.25·cos 30° = 0.7835, so it lies past the chord. This reproduces the trace's corner readings exactly (0.14 at the rim corners, 0.79 at the node; sure).
- The cure cannot work there. `inside_point` inserts the chart centroid, which lies nearer the rim line in the chart and so further past the chord in space. The first one is at v = 110°, the trace's 1.920. Each round folds again (sure).
- The condition is the rim chord's sagitta against how far the first lattice row has moved in from the rim: 1 − cos(w/2) > (r/R)·sin(first row's offset in v), at a node under the chord's middle. It scales with the tube's ratio r/R and goes to zero width as the tube thins. It is the frustum's shape of defect.
- It also explains N = 6 and 8 on this body: at 6 the node falls on a chord's end, and at 8 the chord's sagitta (0.087) is under the row's depth (0.177).
- A filed, open row already has a torus face refusing `FoldedTriangle` at N = 8 with "cause open": tube 0.5 on ring 10, less a corner brick, at δ 3 and 30. I expect it is this.
- **The one measurement:** the same construction at N = 8, tube radius 0.1, the box's face swept from x = 0.3 to 0.7, δ 1e9. Does any cell end its fold budget on a rim side? I predict yes near x = 0.574: rim chords of 50°, a node at (180°, 135°) at radius 0.929 against the chord's 0.906. If no cell refuses at tube 0.1 and 0.05, the torus arm states a width and the value is 6.

**3. The value.** 5 if that measurement finds the fold at N = 8 (likely); 6 if it does not.
- A consequence you should see either way: a smaller N reaches both fold defects more often. On this construction, with a node under a chord's middle, the tubes that fold at a δ past the body run to about r/R 0.13 at N = 8, 0.21 at N = 6 and 0.27 at N = 5 (computed).
- So I would cure the torus-rim fold and the frustum walk before N moves. That is order of work, not a width holding N up.

**4. The clause, as I would sign it.** Drop "One binds": which width binds is the code's assertion to state, and the README would be keeping it in step by hand. The sentences that change:

> A lane states a width where a piece wider than it gives a wrong mesh or a refusal the lane cannot cure, whatever the body's proportions. A fold the lane cures with a point is a corrected first guess (`[mesh.sizing]`). A fold whose width shrinks with the body's proportions is reached at every count, and is a defect, filed as one. Stated today: the walk's quarter turn. A walked cylinder face's triangle lies within one piece, and is wound into the face once its third corner is a quarter turn round from the middle of a short opposite side (`[mesh.winding]`).

This is true whichever way question 2 falls. If the torus arm turns out to need a width, it is added to "Stated today" as a second item.

**5. Your two questions.**
- (a) Whether a coarse mesh owes a look: unchanged. Recommendation: no.
- (b) The rule, reworded: does a width hold N up only where it is a fixed fraction of a turn that gives a wrong mesh or an incurable refusal on any body, so that a fold whose width shrinks with the body's proportions is filed as a defect and does not hold N? Recommendation: yes.

## For the orchestrator

- **My error.** "The N = 5 refusal runs under the test-only switch; natural refusals begin at 4" was read off the test's body list, not traced. Strike it from the row wherever my reports put it.
- **Trace (ii) confirms the candidate I named in round 1** (`join::point_at`'s torus branch, raised by `join::held`), and makes `point_at`'s doc sentence false at N = 4: the lanes do lay a quarter-turn side there. N = 4 is below either candidate value, so it changes no number.
- **The arithmetic behind the prediction, so the lane can check it.**
  - Top circle radius 1; the box x ≥ c leaves a rim arc of 360° − 2·acos(c). At c = 0.5736 that is 250°, five chords of 50° at N = 8, the middle one centred at 180°.
  - The face's u window is 360° − 2·acos(c/(1 − r)). At r = 0.1 that is 259.2°, six columns, so a node sits at 180°.
  - Rows: 180° of v in four pieces of 45°, so the first row is at v = 135°.
  - Rim chords take the cap, not the realised column (`AnalyticRow::width`), which is why counts on the rim and in the window can differ. They differed at N = 5 on the traced body (three chords of 80°, four columns of 65.9°).
- **What I could not read:** whether `trimmed::repeat_columns` or the clearance moves that node, and which node Delaunay gives the rim side. Hence a sweep over the box's position, not one cell.
- **Second check, cheaper:** run the filed thin torus (`a-thin-torus-less-a-corner-brick-refuses-folded-at-a-coarse-delta`, δ 3) with the same instrument at N = 8. If it is raised at the fold budget's end with points converging on a rim line, the class is shown at 8 with no new body.
- **Where the defect belongs.** A new row, or that thin-torus row. Its statement: the chart arm lays a lattice node past a boundary chord in space, and `inside_point`'s chart centroid cannot take that fold apart on a rim that is a chart line. The README's "the lattice keeps clear of the boundary" measures clearance in the node's own steps per chart axis; the region to keep clear of is the chord's sagitta. That is a change to a ratified bullet's content, so it is Ev's when someone designs the cure. I have not designed it.
- **`TessellateError::FoldedTriangle`'s doc** describes exactly this case ("a lattice point inside the UV trim polygon but past the 3-D chord beside it") and promises the rebuild takes it apart. On a rim along a chart line it does not. Belongs with that row.
- **Trace 4** supports doing the cures first: the cure's cost is flat from 8 to 6 and the only new face at 5 is this one, so with it cured nothing measured in the fast set separates 5 from 6. The slow set and `sweep` at 5 remain owed.
- **Limits.** I read `question.md` and, in my checkout, that thin-torus row and `trimmed::inside_point`. Nothing was run.
