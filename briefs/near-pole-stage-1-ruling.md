# The near-pole circle — stage 1, ruled (08:41Z 2026-12-05)

**Go on to stage 2 with route (A), the schedule graded along the edge. It is
not a question for Ev, and no designers weigh it.** Why, so the PR body can
say it:

- What `crates/mesh/README.md` `[mesh.sizing]` decides in its rim-chord
  bullet is that a lane whose theorem is about grid cells chords its rims at
  its own grid step, and the next bullet's premise, "a boundary chord spans at
  most one lattice step". (A) keeps both verbatim and meets the premise per
  chord. The sentence that states it as a COUNT over the whole span was
  written by a unit's commit (`b17f584ba57`, 2026-11-14, the one-rule chord
  unit), as the description of that unit's code; it re-words with the code
  that changes what it describes (`CLAUDE.md`, Git workflow).
- (A) dominates (B) on your own table: (B) misses the cone's and spindle's
  apexes, which are geometry and the same class; fails a face that holds its
  pole's antipode; and puts back in the mesher the re-chart PR 7602 retired.
- The headline of the rule is "as coarse as possible without extra work", and
  the uniform ask is what costs here: 22,638 against 164.

## What the rule is, and what it must keep

1. **One sentence, by purpose.** Each chord's image, on each face of the edge
   that reads a lattice, spans at most one lattice step on each chart axis,
   certified per piece from the image's speed bound over THAT piece. The
   README's count sentence and `chords.rs`' module doc become that sentence,
   present tense; the premise sentence is not touched. Quote before and after
   in the PR body.
2. **Chord points stay a pure function** of what the module doc lists
   (carrier and interval, endpoints, each face's lattice and the half-edge's
   image on it, δ), minted once and read by both faces. Rows: the schedule of
   an edge is bit for bit the same whichever face or half-edge asks first, and
   whichever way the edge is walked.
3. **Never finer than today.** On every edge, the graded count is at most the
   uniform count this tree asks. A counterexample search over the corpus's
   edges and over poses; a counterexample is pinned as a static row. If it is
   false somewhere (a floor that rounds up per piece), say where and by how
   much rather than weaken the sentence.
4. **The yardstick.** Near a pole the count grows as log(1/d), not 1/d. A row
   states that with a factor argued from the halving, not fitted: the tilted
   pair from d 1e-2 to 1e-6.
5. **Crease joints** are forced cuts at `geom_brep::sub_arc_joint`'s own
   expression, so `sweep::skin`'s knots land bit for bit. A row and the
   mutant that moves a joint by one ulp.

## The halving: this program has been bitten here three times

PR 8033's speed bound halves too, and its cap surfaced the same defect three
times (a turned quarter, a torus tube, a sphere band near a pole): a count
that depended on where the dyadic cuts fell against the pose. So:

6. **Pose.** The counterexample search turns the pose continuously (the
   circle's phase against the dyadic cuts, d, the tilt, the radius ratio) and
   reads the spread of the count across phase at fixed geometry. State the
   allowance by what it rests on. A static row holds each mechanism you find.
7. **The stopping rule and the depth** are stated by what they rest on, with
   no measured number in a doc that no test holds. "Halving while it lowers
   the certified count" must be deterministic and must not stop early on a
   plateau that a deeper cut would break (a piece whose bound does not drop at
   one halving and drops at two): show which, with the case.
8. **A stated work bound, counted and not clocked.** A part that stays wide
   however it is halved doubles the work per level (PR 8033 found 2^20 by a
   mutant). The search's work is bounded by a count with a row that reaches
   it, and exhausting it does what stopping does (a sound, coarser-than-ideal
   schedule or the existing typed refusal), never a new refusal for an input
   whose pieces would read.
9. **The nets.** 2–35 s against 0.1–0.3 s does not ship. Your stage-2 table
   has, per pose, uniform and graded wall time; no cell that meshes today gets
   slower by more than you can state and defend, and the bar is the one in
   `memories/orchestration-model.md` (a test over the fast-set bar goes to
   the slow set by the gate's own rule, not by choice).
10. **What refuses after.** `MAX_SPHERE_EDGE_CHORDS` retires only if what
    replaces it keeps its property (a coarser δ never refuses where a finer
    one meshes) or the docs say truthfully that it does not. `ThroughPole`
    stays. `ChordBudget`: keep the name only if it is still a chord budget.
    `sizing::MAX_COUNT` still bounds every edge.

## Scope

11. **The cone and the spindle at their apexes** are the same rule in
    `tighten`, so they are in: rows for each, and the table. The spline arm
    and the ring torus get what the rule gives them, measured, no more.
12. **Folds are not this unit's** unless the grading causes one: "the rod at
    δ 2e-2 folds graded where uniform meshed" is yours to explain before the
    fold point arrives. Say what the grading did there (a long chord beside a
    short one?) and whether main's fold point is a cure or a cover.
13. **What moves**: every pinned count, digest, budget row, golden and render,
    listed with direction and re-baselined; none is a target. The memo digests
    move; say so once. The row asks whoever cures the density to re-take
    PR 7573's pair-trigger cost on `sweep`'s meshing modules: do, once main
    is merged in.

## Bases, and order

Build on the tree you have. PR 8033's head (depth 20 in the spline speed
bound, a part budget) and PR 7615's are still not up; I will say when. When
PR 8033's head is up, merge it (it brings main, the join and the fold point)
and re-take the folds and the nets before anything else.

**Send me a second interim when the rule is in code and the stage-1 tables are
re-taken on it** (what the schedule is, the three count columns, the times,
what refuses), before the mutants and the class rows; then go on unless I say
stop. Then the final report as the first brief says, with a PR body in full.
The review is a dual, sequential one; do not open the PR.
