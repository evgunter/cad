## For Ev

**1. Met.** We hold one final state:
- **The rule.** A width holds N up only where a wider piece gives a wrong mesh or a refusal the lane cannot cure. A fold the lane cures by adding a point is a corrected first guess, as `[mesh.sizing]` treats a step.
- **The width that binds, and where.** The walked lane's quarter turn (`trimmed::walk_face`). Every walked triangle lies within one chord of one row, and on a cylinder it is wound into the face once its third corner is a quarter turn from the opposite chord's middle. The walk refuses that with no cure.
- **The value.** N = 5 expected (likely), computed and not chosen, and unmoved by the boundary clearance. It waits on the traces.
- No split remains for you to rule on. My round 2 question (b), one piece against the boundary reach, is withdrawn: the other designer dropped the boundary reach for the same reason I did.

**2. I would sign the other's README wording as it stands.** The two differ only in sentences. Theirs states the rule and the binding width more plainly than mine, and adds no bullet to `[mesh.winding]`, which I also hold. I checked its one technical sentence ("across a chord a quarter turn wide a triangle on a cylinder can be wound into its face"): it is the limiting case of a short chord at one end and the third corner at the other, and it is correct.

Your questions are then the other's two, which I also sign:
- (a) Is how round a thing looks, at a δ that asks nothing of it, any concern of the certified mesher? Recommendation: no.
- (b) Does a width hold N up only where a wider piece gives a wrong mesh or a refusal the lane cannot cure? Recommendation: yes.

## For the orchestrator

**3. Wrong or loose by reading the tree.** Nothing that changes the state; two precisions:
- "Boundary triangles that reach 1 + clearance steps (91.8°) live here [the chart lane]" is not true of cylinder faces. `chart_table::AnalyticRow::lattice_rows` lays no row on a cylinder, so the cylinder's chart arm has no lattice node and no clearance: its triangles join boundary points only, and their reach is unbounded at every N. The 91.8° figure applies to cone and torus faces, where the fold angle is not a quarter turn anyway. This strengthens the shared conclusion; it should not be carried into the `[ev]` PR as written.
- "Walked lane" and "chart lane" are one route in the code: `tessellate::Route::Chart` calls `trimmed::tessellate_trimmed`, which walks a face `trimmed::walkable` accepts (`walk_face`) and triangulates the rest (`TrimmedFace::attempt`). The named constant for the quarter turn therefore belongs beside `walk_face` in `trimmed.rs`, not in `ruled_walk.rs`, which lays triangles and reads no winding.

**Not checked by either of us:** whether `trimmed::walkable` keeps shallow frustums off the walk (the other's trace 2). I agree it is a defect reachable at N = 8 if it does not, and not a width.

**Trace order:** I accept the other's list of five as it stands. Its item 1 (a forced walked cylinder with a short chord opposite a full piece, folding at N = 4 and not at N = 5) is the cheapest confirmation of the binding width and should run first.

**Limits.** One extra file read this round; nothing run. All claims are by reading.
