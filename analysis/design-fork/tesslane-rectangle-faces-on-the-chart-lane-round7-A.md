**What moves me.** The other reply's cause for the thin torus. I checked the citations, and they hold:
- `trimmed.rs` feeds `validate::wound_against` with `self.outward(validate::centroid(tri))`.
- `AnalyticRow::outward` reads the normal "at the foot of `p`" through `geom_brep::implicit_outward_normal`, which takes the nearest point of the whole carrier.
- I re-did the arithmetic by hand and it is consistent:
  - At δ 0.7 the chord across one column sags about 0.3, far past a tube radius of 0.05. A triangle's flat centroid can therefore sit past the tube's far wall. Its nearest carrier point is then on the far side, where the normal points the other way, and a sound triangle reads folded.
  - At δ 0.18 the sag straddles the radius, so there are fewer folds, which matches the measured trend.
- Not run, so likely.

**Is my round-6 text answered?** Yes.
- I had left open which lane is right. That was too cautious once the read point is known: the curved lane's mesh is not at fault, and the chart lane's read is.
- My clause "greater only where the page requires it" existed only for the case that the curved lane was at fault. With the cause known it is not needed.

**Final position.**
- **2. The thin torus.** The condition of the unit is that the chart lane's fold read is fixed, by reading the face's normal at a point of the triangle's own patch (the surface at the triangle's chart centroid). After that the thin torus takes no extra triangles and does not refuse. The fix reaches every torus and spindle face the chart lane takes at δ above its tube radius, not only rectangles. The one check to run is the one the other reply names: read the triangles the census flags with the normal taken at their chart centroid, and see whether any still reads folded. If any does, the cause is not the read point, and this comes back to us.
- **3. The acceptance line.** I take the other reply's line: "no rectangle takes more triangles on the chart lane, before the join's split, than on the curved lane today, and fewer only where the cause is named…".
- **4. The third thing written twice.** I take the other reply's wording: "how a triangle's winding is held outward: the curved lane by construction, reading nothing; the chart lane by reading each triangle against its surface". The final state is one read, on every face, at a point of the triangle's own patch.
- **The two reports now agree on every point.** My `For Ev` changes in points 2 to 4, so here it is whole.

## For Ev

**Recommendation: do unit 6** (likely). One lane meshes every non-planar face, reading the face's place in its chart from the stored lift. The curved lane and its walk retire. Three conditions are part of the unit:
- a cone or cylinder rectangle goes to the chart lane's ruled walk;
- the thin lemon meshes on the chart lane;
- the chart lane's fold read is fixed, so that a thin torus at a δ above its tube radius takes no extra triangles and does not refuse.

**Terms.**
- *Lift*: a loop's stored chart images, placed end to end.
- *Curved lane*: `mesh::curved`, today's lane for rectangles of the chart's iso lines.
- *Chart lane*: `mesh::trimmed`, which takes every other curved face. It has two emitters:
  - the *lattice arm*: lattice points plus a constrained triangulation, corrected where a triangle's certificate reads over δ. On a cone it works on the cone unrolled flat.
  - the *ruled walk*: joins a cylinder or cone face's two rows (its rims, or a rim and the apex) in order of angle. It has no lattice and a proof that every triangle is within δ.
- *Rows*: lattice lines of constant `v`.
- *Fold census*: the chart lane's read of each triangle's normal against the surface's outward normal. A triangle that reads inward gets a point inside it and the face is rebuilt; after six rounds the face refuses `FoldedTriangle`.

**What the measurements show.** Every face the curved lane takes was meshed on both lanes at δ, 2δ and δ/2, over `mesh`'s suite and `sweep`'s meshing modules, and over the tour's budget set in the first run. The measurements do not test "a rectangle is a case of the chart lane". They show three things written twice:
- **the lattice a chart lays**, once per lane;
- **a loop's place in its chart**: from the lift, and again by inverting the chart at edge points;
- **how a triangle's winding is held outward**: the curved lane by construction, reading nothing; the chart lane by reading each triangle against its surface.

Every triangle difference measured is a line of the diff between those copies:
- **Cylinders and cones, on the walk.** Equal to the curved lane on every face: 4,671 of 4,671 cylinder and 1,105 of 1,105 cone face rows in `mesh`, and 3,033 and 210 in `sweep`, at all three δ. No face refuses that the curved lane meshes. The worst deviation is δ on both lanes. The walk takes under half the time. The earlier 29 times the triangles on cones came from sending them to the lattice arm, whose cone rows "move no bound" by their own doc. (sure)
- **Spindles.** Equal on every face that meshes.
- **Sphere pole faces (85).** Both lanes guard one condition: no vertex held at two chart places with exactly one column between them. The curved lane cures it with the least count, 3 columns; the chart lane doubles to 4. Stepping by one equals the curved lane on every sphere face tried. **The rule is the least count.** (sure)
- **Torus quarter-bands (20 face rows).** The curved lane is 1.5 times finer. Its window, inverted from edge points, spans a quarter turn plus up to 6·10⁻¹⁴, and at a step of exactly π/4 that rounds up to 3 rows where the lift's exact π/2 gives 2. The curved lane is not the standard. (sure)
- **The thin lemon** fails on the chart lane. Its spindle face's boundary is one meridian seen at both ends of the chart, and its `v` span is under one step, so no row is laid. Every triangle then joins copies of one point and is dropped. The curved lane floors that strip at one row, and the floor belongs in the chart table. (sure of the cause; likely that the floor cures it)
- **The thin torus** (tube radius 0.05, a public revolve) at δ 0.18 to 0.7.
  - Both lanes lay the same lattice. The chart lane's fold census adds 146 to 474 points (2.5 to 7.6 times the triangles), and at δ = 3 it refuses.
  - The cause is where the census reads the normal. It reads the carrier's normal at the point nearest the triangle's flat centroid. On a tube thinner than a chord's sag, that centroid sits past the tube's far wall, the nearest point is on the far side, and a sound triangle reads folded.
  - The read belongs at a point of the triangle's own patch.
  - This reaches every torus and spindle face the chart lane takes today at δ above its tube radius; a fillet at viewer δ is such a face. (likely: by arithmetic, not yet run)
- **One band takes 4 more triangles.** It runs under a test switch that splits every inside side. Both lanes lay the same lattice nodes, and the two extra split sides come from different diagonals. That is not density. (sure)
- **Every other face the chart lane refuses** belongs to a body invalid at rest: hand-placed test bodies, a strutted cap, cylinders re-charted or sense-flipped under their old rows. The curved lane refuses 47 of the 48 winding-loop face rows too, under other names.

**The final state.**
- **Route.** A plane, or the chart lane. `curved.rs`, the edge-point walk (`walk::loop_polygon`), the rectangle test in the route, `pole_columns` and `grid_counts` go. Every boundary reads its stored row.
- **Emitters.** A cylinder or cone face whose lift is two rows is walked, with the shape read from the lift, not from edge kinds. Every other face takes the lattice arm.
- **The chart table states once:**
  - the steps from each chart's cell bound;
  - the pole guard, cured by the least count;
  - the one-row floor for a strip on one meridian.
- **One read of a triangle's winding against its surface**, on every face, at a point of the triangle's own patch.
- **Refusals.**
  - A loop that winds round its chart refuses in one place, the lift's door.
  - A face with no stored image refuses typed. The finish derives every image, so only an unfinished body reaches that.
- **Still possible afterwards:** the lattice arm's cone rows on cone faces that are not rectangles (below).
- **Consequences.**
  - Every swept face's bytes move once (the D9 goldens, the tour rows).
  - Counts fall on the quarter-bands and on thin tori at large δ, and hold on every other face measured. A count taken after the join's split follows the triangulation's diagonals, which move.
  - Cylinder and cone rectangles take under half the wall time; sphere, torus and spindle rectangles take 1.1 to 1.5 times.
- **Reversible.** Nothing a body stores changes.

**The cone's rows on faces that are not rectangles.** They are not this unit's to fix, but the page must say what they are.
- They are not sizing, and they move no bound.
- They cannot simply go: with them off, 98 of 249 such cells refuse once the correction's six rounds run out.
- They are far too many: where the rowless face meshes, faces through the apex take 4% of today's triangles.
- A likely cause, not measured, is the flat unrolling, which lost to a column-strip plane on cylinders.

So they go on the page as *quality, and a debt* until a design pass of their own.

**The other answers.**
- **Stop at unit 4.** It keeps all three second copies, and it leaves the fold read wrong on the torus faces the chart lane already takes. Its only merit is the cost of change.
- **A plus a rectangle fast path.** It recovers the 1.1 to 1.5 times, at the price of a third emitter and a rectangle test in the route. It can be added later with a measurement. I lean against it.

**Text I would change** (the page is yours, ratified).
1. **`crates/mesh/README.md`.**
   - "Each lane (curved, trimmed, NURBS) chooses its grid step…" becomes "Each chart's lattice step comes from the bound on a triangle inside one cell of that lattice, the coarsest the bound allows at δ."
   - The rim-chord bullet reads every face's stored row (`Pcurve::speed_bound`).
   - `MAX_CORRECTION_ROUNDS` drops its lane names.
   - Under the mesher's other constants, add:
     > **quality, and a debt:** the lattice arm's rows on a cone face it does not walk (`AnalyticRow::lattice_rows`). They are not sizing: a cone's cell bound reads no extent along a ruling, and the rows move no bound. They shape the triangulation so that the correction ends inside its budget. Measured without them: about four in ten such faces refuse typed with the budget spent, and of the rest those through or near the apex mesh at a small share of the triangles. They go when a cone face meshes without them.
   - The page then names no lane.
2. **The unit's stopping rule** ("if the chart lane cannot match the curved lane's density, stop at unit 4"). It was agent-written, and I found no words of yours on it. Replace it with:
   > Acceptance: no rectangle takes more triangles on the chart lane, before the join's split, than on the curved lane today, and fewer only where the cause is named; no face of a body valid at rest that the curved lane meshes is refused. Where a face fails the first, the arm that breaks the page is fixed for every face it takes; where one fails the second, the question is whether validity admits it.
3. **The unit's "every boundary point is on a lattice line"**: drop it. It is false as measured, and nothing needs it.

**Yours:** unit 6, and the README wording, including the cone rows' entry.
**Not questions:**
- walking ruled rectangles;
- 3 pole columns;
- the row floor;
- the fold read's point;
- faces with no stored image;
- loops that wind.

**Separate, not on this PR:**
- what a cone face that is not a rectangle lays;
- the seamless band, which DESIGN `[topology]` keeps valid and both lanes refuse today.

**Confidence.**
- the recommendation: likely
- walked rectangles, the pole rule, the quarter-band cause, the lemon's cause, the band's 4 triangles: sure
- the row floor curing the lemon: likely
- the thin torus's cause: likely, until the check below is run
- the cone rows as a debt: sure of the numbers, not of the cause

## For the orchestrator

- **The check the thin torus needs** (the measuring lane is being asked for it): for each triangle the census flags on `extreme_torus` at δ 0.7, read the outward normal at the surface point of the triangle's chart centroid instead of at the carrier point nearest its flat centroid.
  - If none then reads folded, the cause and the condition stand as written.
  - If any still does, the cause is not the read point. Come back to both designers before the `[ev]` PR.
  - Also run the body through the at-rest probe.
- **File it** as a TESSLANE issue that is a condition of unit 6: "the chart lane's fold read takes the carrier's normal at the point nearest a triangle's flat centroid, which on a tube thinner than a chord's sag is on the far side". Cite `trimmed.rs`'s emit pass, `chart_table::AnalyticRow::outward` and `geom_brep::implicit_outward_normal`. It reaches non-rectangular torus and spindle faces on main at δ above the tube radius.
- **Correct with the unit:** `validate::wound_against`'s doc says it is "the one reading of a fold every lane … make", but `curved.rs` has no caller.
- **"Before the join's split"** needs a per-face count taken before the split; record it if the lane does not.
