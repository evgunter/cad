# Designer B, round 2

## 1. Where we agree, and where we differ
**Agreed from the start:** relations are stored; dimensions are variables; an under-fixed
sketch refuses and the GUI fixes the rest visibly; an extra relation refuses naming the whole
set; a claim only to be checked is an assertion; nothing follows the history of edits; W2's
box, the opaque bytes and G2's "own document" go; ezpz is at most a proposer; the design is P1.
**I now agree with A, having differed:** geometry is stored as steps and the unknowns are
numbers in steps (my form of pieces and loops is withdrawn); and our own numerical solve sits
in evaluation (my "no solver in `build`" is withdrawn).
**Still different, each as one question about the final state:**
- **Q1.** Is the solution chosen by one rule (the path from the drawing), or by written sides
  wherever a closed form exists and by the drawing only for the rest?
- **Q2.** Does the document say that the drawing is a solved assignment once anything has been
  redrawn, or does it claim "no solved number is stored"?
- **Q3.** Does a stated relation establish its coincidence for the `unproven-coincidence` lint
  as a mate does, from the first build, or only "until the lint learns to read relations"?
- **Q4.** Does the path hold the replay's discrete structure fixed and refuse when it flips?

## 2. Each difference
**Steps, not pieces (moved).** A's argument: a second form means two vocabularies for an
outline, two sets of names and two fillets (`[one-way]`), and a piece named by step id and role
survives every re-solve. My premise, that order of determination differs from order of
traversal, is met by A's "a relation may read any piece in either direction, since the profile
is solved whole", and A's relations are undirected. With step numbers as the unknowns a
geometric planner has no entities to order (a measure of piece k composes every bearing-taking
step before it), so my planner goes with my form.

**A solver in evaluation (moved).** Two facts. I could not show that sides on relations decide
every two-root step, which is the only answer to A's objection that sides move when a relation
is added. And my final state needed a numerical rung for what closed forms cannot order, so it
held *two* rules for choosing a solution where A's holds one (`[simple.uniform]`). That the
residuals are readings of our own replayed pieces, at every scalar, settles build over bind.

**Q1, sides or path.** On A's triangle both give P above at `w` = 85 and after 95 → 60, and
both refuse at 95. On my slot both give the same slot, and A's linear elimination recovers my
closed form. The hardest case I can pose for the path: P is where a ray from A at angle θ
meets the circle of radius 40 about B, 60 away, which exists for θ ≤ 41.8° and θ ≥ 138.2°.
Drawn at 30° and edited to 150°, the straight path crosses the gap and A refuses "follows until
41.8°"; a written "first crossing" would answer. I accept the refusal: nothing the person did
says which crossing at 150°, and A offers both, proved (`[intrinsic.no-guess]`). The hardest
case for sides is any block of degree above two (a point on an ellipse, an arc fixed by its
length), where sides say nothing and a drawing is needed anyway. **Position now: one rule, the
path.** Closed forms beyond the linear may be the *means* of following it (under one square
root, "the path is clear" is "the discriminant keeps its sign") and choose nothing: the lane's.

**Q2, what the drawing is.** Not answered in A. A's rule 1 says no solved number is stored, and
A's redraw rule says a drag, or adding or removing a relation, "replaces the drawing with what
is on screen", which is the solution. So after the first redraw the drawing is W1's committed
assignment with the values it was solved under, typed and keyed instead of opaque. I think
that is right: no intrinsic statement selects a root in general, so the choice must be a
datum, and `[intent.stored]`'s "ideally nothing else" gives way exactly here. But the PR must say so (W1's form changes and its substance stays), or Ev
ratifies a sentence the design does not keep. Two consequences to state: two documents alike in
steps, relations and values, redrawn at different moments, can build different shapes at a
later edit; and a Python author says "above" only by an `about(…)` guess, or by writing a
construction step, which carries a side.

**Q3, the lint.** My round-1 argument is partly answered by a fact neither report used:
`[coincidence.structural]`'s first rung is "the equivalence the document's constructions and
statements generate", as a mate does. `parallel(bottom, plate.bottom)` is such a statement
however it is solved, so a solved sketch loses only identities *derived through* solved
numbers, and my round-1 claim was too strong. But A
leaves this for later ("until that lint learns to read relations"). I hold it is part of the
design: the relation is the very statement `[intent.checked]` asks the author for.

**Q4, structure along the path.** Not addressed in A beyond "what a fillet draws is not
readable by a relation at first". Replay chooses structure at `f64` (PP1: fillet gates and
candidates, joint kinds). Along a path those can flip, the residuals are then not smooth, and
no containment holds across the flip. The rule I would add: the path runs under the structure
recorded at the drawing, each piece re-runs its verdicts, and a flip refuses by name, as
`Flipped` does between lanes. A's open item (`each k` when a count changes) is the same.

## 3. A third state
None better than A with Q2 to Q4 settled. *Sides as the single rule, the solver only finding
the solution they name,* needs a global proof that the signs leave one solution, which I cannot
give. *Sides read once from the drawing and kept whatever the path does* answers 30° → 150° but
is a second rule beside the path. *My round-1 state with A's solver as its rung* has two each.

## 4. Numbers that would change my mind
- **How often the path refuses where a person sees one answer.** Above about 5% of edits that
  change a value by up to half, or about 10% of first solves from a rough drawing: the path
  fails as the one rule, and I return to written sides where closed forms order.
- **Share of published sketches that closed-form steps order whole.** At 98% or more, *and*
  with every two-root step decided by a side on its own relation, my round-1 reading is total
  enough to weigh again against the cost of the drawing. At 90% or less it is settled.
- **Unknowns left after linear elimination:** none in the median real sketch makes Q3 nearly
  moot. **Structure flips met along paths:** any makes Q4 a first-build rule, none a backstop.

## 5. Recommendation as it stands (likely)
A sketch stays a profile written in steps. A number a step reads may be *sketched*, and
*relations* over the profile's measures fix it; `hold` fixes one where drawn. The document
stores the steps, the relations and the drawing (the sketched numbers and the values the
profile read, as last drawn or redrawn), which after a redraw is a solved assignment and is
said to be. The solution is the one reached from the drawing along the straight path of values,
proved unique piece by piece under the drawing's replay structure; a merge or a flip on the way
refuses and says where. Our own deterministic Newton solves, in evaluation, after exact
elimination. A stated relation establishes its coincidence as a mate does. A's five refusals
stand. W1's form, W2, W3 and W6 change, W4 stays, and `[open.sketch-solver]` closes.
Confidence: steps and relations **likely**; the path as the one rule **likely**, resting on its
refusal rate; Q2 **sure** of my reading of A; Q3, Q4 **likely**. A's scripts unchecked by me.
