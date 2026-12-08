## For Ev

**Position: moved to 5, and met.** I now hold the rule the other report holds: a width holds N up only if a piece wider than it gives a wrong mesh, or a refusal the lane cannot cure. A fold that the lane cures by adding a point does not count. Under that rule my round-1 reason for 6 falls, but a quarter-turn width per piece survives in one lane that cannot cure a fold. That gives **N = 5** (likely). It still waits on the traces below.

**1. What moved me.** The other reply quotes `[mesh.sizing]` against the margin I accepted in round 1. The argument that moved me then, the boundary reach of 1 + clearance steps under a quarter turn, is answered by it. Only the chart lane lays triangles that reach that far, and the chart lane cures folds. Demanding that its worst boundary triangle provably cannot fold is the margin the clause forbids.

**2. The rule I hold, in `[mesh.sizing]`'s words.**
- "The step is a first guess, and the certificate decides … where one reads over δ the lane adds a point there and triangulates the face again. It refuses typed when its round budget ends."
- "Where there is none [no proof that the first guess is never corrected], nothing is owed and nothing is shrunk in its place."
- "No safety factor. A step is never shrunk 'for margin'."

What the clause asks of a first guess that a check later corrects: nothing. The lane corrects it, and the guess is not shrunk ahead of time. The fold read is that kind of check where a lane has a cure. Where a lane has no cure, there is no "decides". The width then becomes a premise of the lane, and it is admitted.

**3. Fact, read in the tree at N = 5 (cap 86.4°).**
- **Chart lane (`trimmed`, lattice and CDT): cured.** A folded triangle is split by a point inside it and the face is rebuilt, up to `MAX_FOLD_ROUNDS` (32) times, on a budget separate from the δ correction. Only at that budget's end does the face refuse `FoldedTriangle`. Boundary triangles that reach 1 + clearance steps (91.8°) live here. What curing them costs at N = 5, in rounds and added points, is not measured.
- **Walked lane (`trimmed::walk_face` over `ruled_walk::Rows::walk`): refused, with no cure.** `row.folded` returns `FoldedTriangle` on the first triangle that folds.
  - The walk keeps every triangle's corners within one chord of one row (the `ruled_walk` module doc, "Why every walked triangle is within δ").
  - On a cylinder of radius 1, take a triangle with chord ends at azimuths 0 and w and its third corner at φ. Its normal dotted with the outward normal at that third corner is h·2·sin(w/2)·cos(φ − w/2). I computed this (sure).
  - So it folds when the third corner is a quarter turn or more from the opposite chord's midpoint. A short chord of one row at one end of the other row's chord, with the third corner at the far end, reaches almost a whole piece.
  - Hence a piece narrower than a quarter turn is exactly what this lane needs (likely). At N = 4 (112.5°) it can fold and refuse; at N = 5 (86.4°) it cannot.
  - On a cone the fold also depends on the frustum's proportions, not only on a fraction of a turn: a shallow frustum folds at small azimuths. No N cures that, so it is not an N premise. Whether `walkable` keeps such faces off the walk I have not checked (unsure).
- **The join (`join::held`): refused, with no cure.** A split piece that folds refuses its face. A piece is part of a side of a triangle the lanes above already laid, so it is no wider than that triangle (likely).
- **Settled only by a run:** whether a natural face at N = 5 ends its fold budget in the chart lane, and at what cost. The run would print every `FoldedTriangle` with its face key and lane, and each face's fold rounds and added points.

**4. The N = 5 evidence.** It does not decide between 5 and 6.
- The volume relation is not a promise of the mesher's.
- The fold appears only under a test-only switch that splits every side inside every face.
- What would restore 6 from the pending `sweep` run at N = 5: a natural `FoldedTriangle` that is new against both main's 27 reds and the N = 6 reds, is not in the sphere-pole class, and traces to either a walked or join face whose pieces are all under a quarter turn, or a chart-lane face at the end of its fold budget.
- Green beyond those sets means 5.

**5. The README line I would sign** (the only clause I would touch):

> **structural:** `MAX_ANGULAR_TURNS` is the widest piece of an angular window, in turns: (N + 1)/N², with N = `PIECES_PER_TURN`. N is computed, not chosen: the least count, three or more, whose piece is narrower than every width a lane states it needs. A lane needs a width when a piece wider than it gives a wrong mesh or a refusal the lane cannot cure; a fold the lane cures by adding a point does not count. Each such width is a named constant beside its lane, with its reason. Today the binding one is the walked lane's quarter turn: a walked triangle's corners lie within one chord, and across a chord a quarter turn wide a triangle on a cylinder can be wound into its face, which the walk refuses. Three is the floor: a closed rim is a polygon, and a vertex seen at both ends of a period has lattice lines between its copies. N says nothing about how round a thing looks; the certified mesher has no angular criterion (`[tolerance.chordal]`). Among the widths that keep a whole turn at N pieces, this cap puts every whole Nth of a turn furthest from a count's edge, 1/(N + 1) of a piece. It is applied once, in `sizing::turn_step` … (the rest as it stands).

The owner's questions:
- (a) Is how round a thing looks, at a δ that asks nothing of it, any concern of the certified mesher? Recommendation: no.
- (b) Does a width hold N up only where a wider piece gives a wrong mesh or a refusal the lane cannot cure? Recommendation: yes.

**6. Met.** Both reports now hold the same rule and expect 5. What separates them is only which site a trace will name, which is not a question for the owner. No split remains to rule on.

## For the orchestrator

**Traces, in order:**
1. Confirm by a forced case that `walk_face` folds at N = 4 and not at N = 5: two rims chorded with uneven pieces, a short chord on one rim opposite a full piece on the other.
2. Check whether `walkable` keeps shallow frustums, which fold at small azimuths, off the walk. If not, that is a defect reachable at N = 8 and should be filed.
3. Trace the natural `FoldedTriangle` refusals at N = 4 (on the bored ball at δ 3) to their lane.
4. Run `sweep` at N = 5. Instrument the chart lane's fold rounds and added points per face at N = 5 against N = 8.
5. Read all 72 cells of the pole-circle row at N = 8, 6 and 5.

**Still owed regardless of the value:** the volume rows rewritten to what is promised, the count pins made to compute from N, and the stale doc lines in `join.rs` and `repeat_columns`.

**The other reply's candidate** (`join::point_at`'s torus branch) and mine (`walk_face`) do not exclude each other. Item 3 names which one fires.

All of the above is by reading; I ran nothing.

