## For Ev

**Position: moved again, to a narrower claim, and not met on the value.** Both rules, read the way `[mesh.sizing]` reads a step, give the same answer through one lane: a walked cylinder face needs a piece under a quarter turn, so N = 5 (likely). The other reply's 6 (then 7) rests on a formula that, by reading, applies to no lane as written.

**1. What moves me in the other's reply, and what does not.**
- Moves me: the cone correction. I extend it. For any surface of revolution, with the short side at radius ρ_A, the far corner at radius ρ_C and height Δz above it, and the outward normal there (n_ρ, n_z), the fold comes at cos ψ = −n_z·ρ_A / (Δz·n_ρ − n_z·ρ_C). That is a quarter turn only when n_z = 0, the cylinder (sure, computed). On a cone or torus the angle depends on the geometry and can be small at any N.
- That correction undoes the 6. The cylinder's chart arm lays no rows and so no lattice nodes (`AnalyticRow::lattice_rows`: "With no row there is no lattice node"). No cylinder triangle therefore reaches "`1 + BOUNDARY_CLEARANCE` pieces". The surfaces that do lay nodes (cone, sphere, torus) have no quarter-turn threshold. So "cap × (1 + clearance) under a quarter turn" describes no face (likely; by reading).
- Does not move me: "the first fold that is not the pole defect appears at 5". That fold is under a test-only switch that splits every inside side; a filed row records such forced folds at N = 8 on other bodies.
- The argument that moved me in round 1 (a fold the lane cures is a corrected first guess, not a width) is not answered there. The reply does not mention the cure.

**2. The rule.** I hold the first, and it is the second read correctly. `[mesh.sizing]`: "The step is a first guess, and the certificate decides." "A triangle is not always inside one cell: a point the grid did not place … can join nodes further off. So every triangle is held to its certificate, and where one reads over δ the lane adds a point there and triangulates the face again." "Where there is none [no proof], nothing is owed and nothing is shrunk in its place." "No safety factor."
- So the clause sizes a step from a triangle inside one cell, and leaves the further-reaching boundary triangle to the check and its cure. It asks nothing more of a first guess that is corrected.
- The winding sizes the cap the same way: from a triangle within one piece. Sizing it from the boundary reach is the shrinking the clause declines for steps.

**3. Each lane at N = 5, by reading.**
- Chart arm (`TrimmedFace::attempt`): **cured.** Each folded triangle gets one point inside it (`inside_point`) and the face is rebuilt, up to 32 rounds (`MAX_FOLD_ROUNDS`), then refuses. Cost: one point per fold per round, one rebuild per round. Cylinder: no nodes, so reach is unbounded at every N. Cone: rows graded on faces past a quarter turn (`reach_graded`). Sphere: the winding gives no width.
- Walked cylinder or cone (`walk_face`): **refused at the first fold, no cure.** Every walked triangle lies within one chord of one row (`ruled_walk` module docs). On a cylinder it cannot fold while a piece is under a quarter turn: 86.4° at N = 5 holds, 112.5° at N = 4 does not (sure). This is the one width I can name that a lane cannot cure. A walked cone can fold at any N for some radii; that is a class, not a width.
- Where two patches join (`join::held`): **refused, no cure.** Whether a wide piece is what folds there cannot be read.
- Only a run settles: whether any natural body refuses at N = 5 from `walk_face` or `join::held`, and what the chart arm's cure costs. It would print, per face: the lane, fold rounds, points added; and per refusal: the function that raised it and the folded triangle's chart corners.

**4. Does the N = 5 evidence decide?** No. It is consistent with 5 and proves nothing: one suite, with `sweep` pending. The pending run decides this way:
- For 6: a `FoldedTriangle` at N = 5, absent at 6 and 8, on a body with no forced split, off the pole-circle rows, raised by `walk_face` or `join::held`, or by the chart arm at its budget's end on a cylinder or torus face.
- For 5: no new red beyond the three rows already red at N = 6.

**5. The line I would sign** (its fourth sentence stands only if the trace of the N = 4 refusals confirms the walked lane):

> **structural:** `MAX_ANGULAR_TURNS` is the widest piece of an angular window, in turns: (N + 1)/N², with N = `PIECES_PER_TURN`. N is computed, not chosen: the least count, three or more, whose piece is narrower than every width a lane states it needs, each a named constant beside its lane. A lane states a width where a wider piece gives a wrong mesh or a refusal it cannot cure; a fold it cures with a point is a corrected first guess (`[mesh.sizing]`). One binds: a walked cylinder face's triangle lies within one piece, and is wound into the face at a corner a quarter turn round from a short side (`[mesh.winding]`). Three is the floor: a closed rim has to be a polygon, and a vertex seen at both ends of a period has lattice lines between its copies. N is not a measure of how round a thing looks; the certified mesher has no angular criterion (`[tolerance.chordal]`). Among the widths that keep a whole turn at N pieces, this one puts every whole Nth of a turn furthest from a count's edge, 1/(N + 1) of a piece. It is applied once, in `sizing::turn_step` … (the rest as it stands).

I would add no bullet to `[mesh.winding]`: the quarter turn is the cylinder's fact, and belongs in `walk_face`'s doc.

Your questions, a line each:
- (a) Does a coarse mesh owe anyone a look? Both of us say no.
- (b) Is the cap sized from a triangle within one piece, as a step is from a triangle within one cell, or from a boundary triangle's longer reach?

**6. The split, for you to rule on.** One of us sizes the cap from the furthest a boundary triangle reaches, so that no triangle can fold by construction: 6 today, 7 when the clearance moves. The other sizes it from a triangle within one piece and leaves further-reaching triangles to the fold read and its cure, as `[mesh.sizing]` does for δ: 5, unmoved by the clearance.

## For the orchestrator

- **The fact that could close the split without Ev.** Ask the other designer to check two things by reading: that the cylinder chart arm lays no lattice node (`chart_table::AnalyticRow::lattice_rows`, "The cylinder: none"), and that the fold angle on a cone or torus is not a quarter turn (their own correction, generalised above). If both hold, the 1 + clearance formula has no face to apply to, and question (b) falls away.
- **What I could not settle by reading.** Which function raises the natural `FoldedTriangle` on the bored ball at N = 4 (faces "3v1", δ 3). Its bore is walked, but with rims chorded alike a walked cylinder triangle sits 56° from its side's middle at N = 4 and does not fold. So the walked lane folds only where one rim carries an extra point (a vertex or a split) beside a wide chord of the other. The refusal may instead be `join::held` on the sphere or torus wall. This is the first trace to run.
- **Trace order, revised.**
  1. The N = 4 bored-ball refusal: raising function, lane, chart corners.
  2. `sweep` at N = 5, read as in item 4 above.
  3. Fold rounds and points added per face at N = 8, 6 and 5 on the `mesh` suite: the cure's cost, which is the only price of 5 over 6 in the chart arm.
  4. All 72 pole-circle cells at N = 6 and 5.
  5. The slit band and the 0-piece split (N ≤ 4): below either candidate, needed only to list the widths.
- **A caution on my own claim.** "Walked cylinder: no fold under a quarter-turn piece" is exact for the cylinder. It says nothing for walked cone faces, where a short chord on the small rim beside a wide chord of the large rim can fold at N = 8. Two filed rows look like that class (`a-ruling-split-a-hair-from-its-end-folds-a-triangle`, `a-needle-funnel-cut-at-its-apex-refuses-folded`); I did not open them.
- **Limits.** One extra file read this round. Nothing run.
