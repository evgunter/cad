## For Ev

**My position is unchanged: 5 (likely), conditional on one measurement.** The torus refusal at N = 5 looks like a defect class that N = 8 also reaches, not a width. The rule stands. It needs one added sentence, which was already in my first round, saying that a refusal reachable at every N is a defect and not a width.

**1. What moves me, and what does not.**
- Moved: I was wrong that the natural refusals begin at N = 4. A chart-arm torus face exhausts its fold cure at N = 5, without the test switch.
- Moved: at N = 4 the refusal comes from the join (`join::held`) on a torus side a quarter turn wide, not from the walk.
- Not moved: the walked cylinder's quarter turn held exactly as read. It folds at reaches of 107° and 91°, and meshes at 88° and 84.75°.
- Not moved: the rule. A chart face that exhausts its cure does not break it. It tests the rule's other half: is there a width below which this refusal cannot happen?

**2. A defect, not a width. The geometry is the shallow frustum's, now in the chart arm.** I computed this; I did not run it.
- **The fold.** Take a triangle whose side is a rim chord of width w on a circle of radius R. It is wound into the face when its third corner lies further from the axis than the chord's midpoint, R·cos(w/2). The filed frustum row reads the same condition as r₁/r₂ > cos(w·sin α / 2).
- **The trace's face fits.** The 80° chord's midpoint is at radius 0.766. The third corner is at v = 150°, so its radius is 1 + 0.25·cos 150° = 0.783, beyond the midpoint, so it folds.
- **Why the cure cannot fix it.** The cure's point goes inside the folded triangle, nearer the rim, which is further out still. So it folds again, and the cure walks to the rim: the trace saw exactly this.
- **Why N = 6 and 8 mesh this body.** At both, the first row's radius lies inside the chord's midpoint. At N = 6: 0.783 against 0.819. At N = 8: rows at 45° steps give 0.823 against 0.904.
- **Not a width.** At every N, a thin enough tube puts a row beyond the chord's midpoint. With both u and v at the cap, the fold comes when R(1 − cos(c/2)) > r·sin(first row's distance from the rim).
- **N = 8 should reach it.** At N = 8 that inequality is 0.096 > (r/R)·sin 45°, so it holds for r/R below about 0.136.
- **The decisive measurement.** Mesh a torus of R 1 and r 0.1, less the box x ≥ 0.5, at N = 8 and δ 1e9. If it refuses `FoldedTriangle` from `mid_cure`, this is a defect, filed with the frustum, and 5 stands. If it meshes, my reading is wrong, the torus arm needs a width, and the value is 6.

**3. The value.** 5, likely, conditional on that measurement. Also, N should not move until the rim-chord fold is fixed in both lanes. Moving it first turns that defect into refusals on ordinary bodies, such as the torus with r/R = 0.25. That is a question of order, not of value.

**4. The README clause.** It changes in the same PR as the number, after the measurement, with no interim wording. The sentences I would sign:

> One width binds: a quarter turn. A walked cylinder face's triangle lies within one piece, and is wound into its face at a corner a quarter turn or more from the middle of the opposite side (`trimmed::walk_face`; `[mesh.winding]`). A refusal some body reaches at every N is a defect of its lane, not a width: a triangle on a rim chord whose third corner lies further from the axis than the chord's midpoint folds at any width, and is cured in its lane (`a-shallow-frustum-walks-into-a-fold`).

The join's quarter turn at N = 4 is not in this text. It may be a second quarter-turn width or the same rim-chord class, and it does not change 5 either way.

**5. Your two questions.**
- (a) Does a coarse mesh owe anyone a look? Unchanged. Recommendation: no.
- (b) Does a width hold N up only where a wider piece gives a wrong mesh or a refusal its lane cannot cure, and not where some body reaches that refusal at every N? This is the same rule with its second half now written out. Recommendation: yes.

## For the orchestrator

- **The frustum row should be widened.** I expect `a-shallow-frustum-walks-into-a-fold` and the torus refusal to be one class: a triangle on a rim chord whose third corner lies beyond the chord's sagitta. One lane cannot cure it (the walk); the other's cure walks into it (the chart arm's `inside_point`). Widen the row once the measurement confirms. A fix probably means splitting the rim chord, or not placing the corner there, rather than splitting inside the triangle. That is not designed here.
- **Order of work:**
  1. The torus with r = 0.1 less the box, at N = 8 and δ 1e9 and 1.
  2. The hosted N = 5 `sweep` run.
  3. Re-run the N = 4 join fold on the bored ball against the same radius test: the folded piece's third corner against its chord's midpoint.
  4. All 72 cells of the sphere-pole row.
- **Unchecked:** my row positions assume rows laid uniformly from the window's start, and I took the v window π/2 to 3π/2 from the trace. I read neither in `trimmed.rs` this round.

