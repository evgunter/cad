**What moved.**
- **Cone rows on faces that are not rectangles.** I had written "a ruled chart lays no rows on any face" into the final state, pending this measurement. Taking the rows off refuses 43 of 95 ordinary cone faces and most faces through the apex. Every one of those refusals is the correction's budget running out. So on faces that are not rectangles, the rows do work today that the correction cannot. That sentence comes out of this unit and out of the `[mesh.sizing]` re-wording. The rows stay as a named exception (below).
- **The thin lemon.** It is the one body that is valid at rest and that the move would turn from meshed to failing. Its fix is a precondition of the unit, not a side issue.
- **Pole count and the bodies behind refusals.** The measurement confirms what both reports said. My recommendation is otherwise unchanged.

## For Ev

**Recommendation (likely): do unit 6.** Every non-planar face is meshed by one lane, the chart lane, from the face's stored lift. The curved lane and its walk retire. Two conditions come first:
- the thin lemon meshes on the chart lane;
- a cone or cylinder rectangle goes to the chart lane's ruled walk, not to its lattice.

**Terms.**
- *Lift*: a loop's stored chart images placed end to end.
- *Curved lane*: `mesh::curved`, today's lane for rectangles of the chart's iso lines.
- *Chart lane*: `mesh::trimmed`, which meshes every other curved face. It has two emitters:
  - the *lattice arm*: a lattice of points plus a constrained triangulation, corrected wherever a triangle's certificate reads over δ;
  - the *ruled walk*: joins a cylinder or cone face's two rows (its rims, or a rim and the apex) in order of angle. It uses no lattice and needs no correction, and it has a proof that every triangle is within δ.
- *Rows*: lattice lines of constant `v`.

**What the measurement is evidence of.** It is not evidence against "a rectangle is a case of the chart lane". It shows that the lattice a chart lays is written twice, once per lane. A loop's place in its chart is also read twice: from the lift, and by inverting the chart at points on the edges. Every difference is a line of the diff between those copies.
- **Cylinder, spindle:** identical on every face.
- **Sphere, 85 pole faces:** both lanes guard the same condition. No vertex may be held at two places in the chart with exactly one lattice column between them; that shape makes a non-manifold fan. The curved lane cures it with the least column count, 3. The chart lane doubles, to 4. Stepping by one instead of doubling makes every sphere face equal the curved lane's. **The rule is the least count.** (sure)
- **Torus, 7 fillet quarter-bands:** the chart lane is coarser and within δ. The curved lane lays a row it does not need, apparently because its inverted window lands just over a quarter turn. (likely)
- **Cone, 29 times the triangles:** this is the lattice arm's cone rows. With those rows off, cone rectangles equal the curved lane on 471 of 643 faces in the mesh suite and on all 195 in `sweep`. There are no new refusals and no correction points. The small remainder is one guard row on full-turn frusta, plus two faces that refuse because the lattice arm triangulates a cone unrolled flat and merges points it cannot tell apart. The ruled walk does neither. *[Pending the walk's count:]* on the walk, every cone and cylinder rectangle takes the curved lane's triangle count. (likely; construction says so, not yet measured)
- **Faces the chart lane refuses:** every such body is invalid at rest (tier 2 or 3 refuses it), with one exception, the thin lemon. The lemon is a public revolve, valid at rest, 16 triangles on the curved lane, and it panics on the chart lane. The likely cause is that the curved lane floors a strip whose boundary points all lie on one meridian at one row, and the chart lane has no such floor. Its fix is a condition of the unit. (sure that the lemon is the only one; likely on the cause)

**The final state.**
- Routing: plane, or the chart lane. `curved.rs`, the walk that inverts carrier points, the rectangle test in the route and the per-lane lattice code all go. Every boundary reads its stored row.
- Inside the chart lane:
  - A cylinder or cone face whose loop is two rows is walked. Its shape is read from the lift (two `v`-constant rows joined by `u`-constant sides, or a rim and the apex), not from edge kinds.
  - Every other face takes the lattice arm.
- The chart table states each chart's lattice once:
  - the steps from its cell bound;
  - no rows on a cylinder;
  - the cone's rows (below);
  - the pole condition, cured by the least column count;
  - the floor of one row for a strip whose boundary is one meridian.
- Refusals:
  - A loop that winds round its chart refuses in one place, the lift's door. Both lanes refuse those faces today, under two names; afterwards there is one.
  - A face with no stored image refuses typed. Every body at rest has one, because the finish derives it.
- Consequences:
  - Every swept face's bytes move once (the D9 goldens, the tour pins).
  - Triangle counts fall on the torus bands and hold everywhere else.
  - Sphere, torus and spindle rectangles take 1.1 to 1.5 times the wall time.
- Reversible: nothing a body stores changes.

**The cone's rows on faces that are not rectangles.** These are not this unit's to fix, but the page must say what they are.
- They are not sizing. Along a ruling the cone's bound needs no step, so the rows "move no bound", as their own doc says.
- With them off and the correction on, many of those faces refuse typed, each one having spent the correction's whole budget. Where those faces do mesh, they mesh at a small fraction of today's triangles. No face meshed past δ either way.
- So the rows shape the triangulation where the correction alone runs out. A likely cause is that the lattice arm triangulates a cone in its flat unrolling. The cylinder's own measurement showed that plane losing to a column-strip metric. This is not measured for cones.
- Until it is, they belong in the page's list of other constants as *quality, and a debt*, beside `BOUNDARY_CLEARANCE`, and not inside the sizing rule.

**Text I would change** (yours: the page is ratified).
- `crates/mesh/README.md` `[mesh.sizing]`:
  - "Each lane (curved, trimmed, NURBS) chooses its grid step…" becomes "Each chart's lattice step comes from the bound on a triangle inside one cell of that lattice, the coarsest the bound allows at δ."
  - The rim-chord bullet reads every face's stored row (`Pcurve::speed_bound`), with no "on the curved lane".
  - `MAX_CORRECTION_ROUNDS` drops its lane names.
  - Under the mesher's other constants, add the cone's rows, *quality, and a debt*: what they are, that they move no bound, what the rows-off run measured, and that they go when a cone face meshes without them.
- The unit's stopping rule, "if the chart lane cannot match the curved lane's density on rectangles, stop at unit 4". It is agent-written, and I found no words of yours on it. It makes the curved lane the standard, which it is not on the torus. Replace it with:
  - no rectangle takes more triangles than on the curved lane today, and fewer only where the cause is named;
  - where the chart lane is denser, the arm that breaks `[mesh.sizing]` is fixed for every face;
  - where it refuses a face the curved lane meshes, the question is whether validity admits that face.
- The unit's "every boundary point is on a lattice line": drop it. It is false as measured, and nothing needs it.

**The other answers.**
- **Stop at unit 4:** keeps two readers of a loop's place and two lattice statements that drift. Its only merit is the cost of change.
- **Keep a rectangle fast path inside the chart lane:** wins back 1.1 to 1.5 times the time on some faces, at the price of a third emitter and a rectangle test in the route. It can be added later with a measurement in hand.

**Yours:**
- unit 6 itself;
- the `[mesh.sizing]` wording, including the cone rows' entry.

**Not questions:**
- the pole count;
- the row floor;
- that rectangles are walked;
- faces with no stored image;
- faces whose loop winds.

**Separate, and not on this PR:** whether a seamless cylinder or cone band, which is valid today, should be meshed or made invalid. DESIGN `[topology]` says "a wall keeps the cuts its author wrote", so it is valid. Both lanes refuse it today, and that is its own reach row.

**Confidence.** Recommendation: likely. Pole rule: sure. Cone rectangles equal on the walk: likely, until measured. Lemon cause: likely. The cone rows as a debt: likely on the measurement, unsure on the cause.

## For the orchestrator

- **The marked sentence.** "On the walk, every cone and cylinder rectangle takes the curved lane's triangle count" rests on the walk's run. Before writing the final line, read these from it:
  - the count per face;
  - how many faces `trimmed::walkable` declines (it reads carrier kinds, Line or Circle);
  - whether the two `DevelopedMerge` faces mesh;
  - whether the full-turn frusta lose `reach_graded`'s row;
  - time per face.
  How each outcome changes the text:
  - **Every face equal:** the sentence stands, written as measured.
  - **Some faces declined:** name them, and have `walkable` read the lift's image forms. A declined valid face that does worse than on the curved lane is a blocker.
  - **Any count above the curved lane's:** trace it before the `[ev]` PR goes out.
- **Preconditions before building unit 6:**
  - The thin lemon's panic is traced and fixed. The row floor is the expected cure; append that to its issue file.
  - `quadric_pair_sections::a_loops_edges_read_simple_knots_at_every_scale` still aborts on allocation with the cone rows off. Find out which face and which arm, because the move must not ship an abort. The product cap issue (`the-chart-lanes-cone-lattice-has-no-cap-on-columns-times-rows`) stands either way.
  - The torus at δ at or above its tube radius gives `FoldedTriangle` on the chart lane only. The body was not run through the tiers. It is a robustness row, not density.
- **Cone-rows issue** (`a-cone-and-a-spline-cylinder-keep-the-rows-…`): append the rows-off table, with every refusal at the budget's end and no face meshed past δ. Its next measurement is the cylinder's own comparison carried over to cones: a rowless cone in the column-strip metric `trimmed_metric` gives a cylinder, against the unrolled flat plane. If that meshes the refusing faces, the rows retire and the README's debt entry goes with them.
- **Errors I carried, now corrected:**
  - "a ruled chart lays no rows on any face" as this unit's final state;
  - the curved lane meshing faces whose loop winds. The data shows both lanes refuse them.
- **Untraced:** the 50 cells where the curved lane lays 9 columns and the chart lane 8. Counts are equal there, since there are no interior nodes, so it is not load-bearing. The torus quarter-band cause is inferred.
- **Stale text:** `work/tesslane/rim-only-sphere-cap-panics-at-census.md` calls (N) provisional and kept out of DESIGN. (N) has since reached DESIGN `[topology]` through the seam clause.
- **Provenance:** for the seam clause, `git log --all -S` in this checkout returned `73d30b0ea87`, a restore commit. The other designer cites `bfe06c69205` (`[ev]`, 2026-10-06). I have not confirmed that.
