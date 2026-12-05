**What moves me.** I move to the other reply on all four points, after checking each in the tree:
- **The extra-triangles band runs under a test switch.** `join.rs` has `tests::FORCED`, and the census tests set it around `forced(...)` ("every side every face has inside split"). So the 4 triangles come from the forced split falling on different diagonals. They are not a density defect.
- **The chart lane reads a fold, the curved lane does not.** `curved.rs`'s emit pass says "This lane reads no fold". The chart lane runs "THE WINDING CENSUS" in `trimmed.rs` and cures what it finds.
- **Nothing in `tessellate` reads outwardness either.** `tessellate.rs` reads only resolution (`UnresolvedWinding`), and `validate::wound_against` is called only from `trimmed.rs` and `join.rs`.

**My round-5b text is answered, and was wrong in two places:**
- Point 1: I called the band a lattice-arm defect to fix before the move. It is a diagonal difference under a test hook.
- Point 2: I said the thin torus's fold points must be fixed so that nothing rises. Which lane is right is not known. If the curved lane's mesh holds inward triangles, the chart lane's extra triangles are what `[mesh.winding]` costs.

**Final position on the four points:**
1. **The band.** Not a defect and not a condition of the unit. It shows that a count taken after the join's split follows the diagonals, so the acceptance line says so.
2. **The thin torus.** The condition of the unit is that the cause is traced, and that no face goes from a mesh to a refusal at a δ in use. The chart lane refuses this body at δ = 3 today, so the condition covers that δ too. If tracing shows the curved lane's mesh points inward, that is a defect on main which the move exposes. What a face thinner than δ should lay then becomes its own small question.
3. **The acceptance line.** I take the other reply's wording ("before the join's split … greater only where the page requires it").
4. **A third thing written twice: whether a triangle's winding is read against its surface.** The final state holds one read of it, on every face. One doc becomes false and is corrected with the unit: `wound_against`'s "the one reading of a fold every lane … make". The curved lane does not make it.

My `For Ev` changes, so here it is whole.

## For Ev

**Recommendation: do unit 6** (likely). One lane meshes every non-planar face, reading the face's place in its chart from the stored lift. The curved lane and its walk retire. Three conditions are part of the unit:
- a cone or cylinder rectangle goes to the chart lane's ruled walk;
- the thin lemon meshes on the chart lane;
- the thin torus at a δ above its tube radius is traced, and no face goes from a mesh to a refusal.

**Terms.**
- *Lift*: a loop's stored chart images, placed end to end.
- *Curved lane*: `mesh::curved`, today's lane for rectangles of the chart's iso lines.
- *Chart lane*: `mesh::trimmed`, which takes every other curved face. It has two emitters:
  - the *lattice arm*: lattice points plus a constrained triangulation, corrected where a triangle's certificate reads over δ. On a cone it works on the cone unrolled flat.
  - the *ruled walk*: joins a cylinder or cone face's two rows (its rims, or a rim and the apex) in order of angle. It uses no lattice and has a proof that every triangle is within δ.
- *Rows*: lattice lines of constant `v`.
- *Fold census*: the chart lane's read of each triangle's normal against the surface's outward normal. A triangle that reads inward gets a point inside it and the face is rebuilt; after six rounds the face refuses `FoldedTriangle`.

**What the measurements show.** Every face the curved lane takes was meshed on both lanes at δ, 2δ and δ/2. That covers `mesh`'s suite and `sweep`'s meshing modules, plus the tour's budget set in the first run. The measurements do not test "a rectangle is a case of the chart lane". They show three things written twice:
- **the lattice a chart lays**, once per lane;
- **a loop's place in its chart**: read from the lift, and again by inverting the chart at edge points;
- **whether a triangle's winding is read against its surface**: the chart lane reads it and cures it, the curved lane does not read it.

Every triangle difference measured is a line of the diff between those copies:
- **Cylinders and cones, on the walk.** Equal to the curved lane on every face: 4,671 of 4,671 cylinder and 1,105 of 1,105 cone face rows in `mesh`, and 3,033 and 210 in `sweep`, at all three δ. No face refuses that the curved lane meshes. The worst deviation is δ on both lanes. The walk takes under half the time. The earlier 29 times the triangles on cones came from sending them to the lattice arm, whose cone rows "move no bound" by their own doc. (sure)
- **Spindles.** Equal on every face that meshes.
- **Sphere pole faces (85).** Both lanes guard one condition: no vertex held at two chart places with exactly one column between them. The curved lane cures it with the least count, 3 columns; the chart lane doubles to 4. Stepping by one equals the curved lane on every sphere face tried. **The rule is the least count.** (sure)
- **Torus quarter-bands (20 face rows).** The curved lane is 1.5 times finer here. Its window, inverted from edge points, spans a quarter turn plus up to 6·10⁻¹⁴. At a step of exactly π/4 that rounds up to 3 rows, where the lift's exact π/2 gives 2. So the curved lane is not the standard. (sure)
- **The thin lemon** fails on the chart lane. Its spindle face's boundary is one meridian seen at both ends of the chart, and its `v` span is under one step, so no row is laid. Every triangle then joins copies of one point and is dropped. The curved lane floors that strip at one row, and that floor belongs in the chart table. (sure of the cause; likely that the floor cures it)
- **The thin torus.** Tube radius 0.05, a public revolve, meshed at δ 0.18 to 0.7.
  - Both lanes lay the same lattice. The chart lane's fold census then adds 146 to 474 points, giving 2.5 to 7.6 times the triangles, and at δ = 3 it refuses.
  - `[mesh.winding]` promises that every triangle's normal points the way its face does. Today nothing reads that on the curved lane.
  - So one of two things is true: the curved lane's mesh holds inward triangles and breaks the page on main unread, or the census fires on sound triangles and its cure is the defect. Not traced.
  - The unit traces it before it lands.
- **One band (`join::tests::every_lane_reads_the_pieces_of_its_split`) takes 4 more triangles.** That test runs under a switch that splits every inside side, and both lanes lay the same lattice nodes. The two extra split sides come from different diagonals, not density. Counts after the join's split follow the triangulation's diagonals, which the unit moves anyway. (sure of the mechanism)
- **Every other face the chart lane refuses** belongs to a body invalid at rest: hand-placed test bodies, a strutted cap, cylinders re-charted or sense-flipped under their old rows. The curved lane refuses 47 of the 48 winding-loop face rows too, under other names.

**The final state.**
- **Route.** A plane, or the chart lane. These go: `curved.rs`, the edge-point walk (`walk::loop_polygon`), the rectangle test in the route, `pole_columns`, `grid_counts`. Every boundary reads its stored row.
- **Emitters.** A cylinder or cone face whose lift is two rows is walked, with the shape read from the lift and not from edge kinds. Every other face takes the lattice arm.
- **The chart table states once:**
  - the steps from each chart's cell bound;
  - the pole guard, with its least count;
  - the one-row floor for a strip on one meridian.
- **One read of a triangle's winding against its surface, on every face.**
- **Refusals.** A loop that winds round its chart refuses in one place, the lift's door. A face with no stored image refuses typed, but the finish derives every image, so only an unfinished body reaches that.
- **Still possible afterwards: the lattice arm's cone rows on cone faces that are not rectangles** (next section).
- **Consequences:**
  - Every swept face's bytes move once (the D9 goldens, the tour rows).
  - Counts fall on the quarter-bands. They hold on every other face measured, except the thin torus until it is traced, and except where the join splits a side, whose count follows the diagonals.
  - Cylinder and cone rectangles take under half the wall time. Sphere, torus and spindle rectangles take 1.1 to 1.5 times.
- **Reversible.** Nothing a body stores changes.

**The cone's rows on faces that are not rectangles.** They are not this unit's to fix, but the page has to say what they are:
- They are not sizing, and they move no bound.
- They cannot simply go: with them off, 98 of 249 such cells refuse once the correction's six rounds run out.
- They are far too many: where the rowless face meshes, faces through the apex take 4% of today's triangles.
- A likely cause, not measured: the flat unrolling, which lost to a column-strip plane on cylinders.

They belong on the page as *quality, and a debt* until a design pass of their own.

**The other answers.**
- **Stop at unit 4.** Keeps both second copies (the edge-point reader with its dust, the lane that reads no fold) and two lattice statements that drift. Its only merit is the cost of the change.
- **A plus a rectangle fast path.** Recovers the 1.1 to 1.5 times at the price of a third emitter and a rectangle test in the route. It can be added later with a measurement. I lean against it.

**Text I would change** (the page is yours, ratified).
1. **`crates/mesh/README.md`.**
   - "Each lane (curved, trimmed, NURBS) chooses its grid step…" becomes "Each chart's lattice step comes from the bound on a triangle inside one cell of that lattice, the coarsest the bound allows at δ."
   - The rim-chord bullet reads every face's stored row (`Pcurve::speed_bound`).
   - `MAX_CORRECTION_ROUNDS` drops its lane names.
   - Under the mesher's other constants, add:
     > **quality, and a debt:** the lattice arm's rows on a cone face it does not walk (`AnalyticRow::lattice_rows`). They are not sizing: a cone's cell bound reads no extent along a ruling, and the rows move no bound. They shape the triangulation so that the correction ends inside its budget. Measured without them: about four in ten such faces refuse typed with the budget spent, and of the rest those through or near the apex mesh at a small share of the triangles. They go when a cone face meshes without them.
   - The page then names no lane.
2. **The unit's stopping rule** ("if the chart lane cannot match the curved lane's density, stop at unit 4") is agent-written; I found no words of yours on it. Replace it with:
   > Acceptance: a rectangle's triangle count before the join's split differs from the curved lane's today only where the cause is named, and is greater only where the page requires it; no face of a body valid at rest that the curved lane meshes is refused. Where a face fails the first, the arm that breaks the page is fixed for every face it takes; where one fails the second, the question is whether validity admits it.
3. **The unit's "every boundary point is on a lattice line"**: drop it. It is false as measured, and nothing needs it.

**Yours:** unit 6, and the README wording, including the cone rows' entry.

**Not questions:**
- walking ruled rectangles;
- 3 pole columns;
- the row floor;
- faces with no stored image;
- loops that wind.

**Separate, not on this PR:**
- what a cone face that is not a rectangle lays;
- what a face thinner than δ lays, if the thin torus's trace finds the curved lane's mesh at fault;
- the seamless band, which DESIGN `[topology]` keeps valid and both lanes refuse today.

**Confidence.**
- The recommendation: likely.
- Walked rectangles, the pole rule, the quarter-band cause, the lemon's cause: sure.
- The row floor curing the lemon: likely.
- The band's 4 triangles being the forced split's: sure of the mechanism.
- The thin torus: sure the lattice is equal and the census adds the points; which lane is right is unknown.
- The cone rows as a debt: sure of the numbers, not of the cause.

## For the orchestrator

- **Checked in the tree:**
  - `join.rs` `tests::FORCED`, and the census tests setting it;
  - `curved.rs`, "This lane reads no fold";
  - `trimmed.rs`, "THE WINDING CENSUS";
  - `tessellate.rs`, which reads resolution only (`UnresolvedWinding`);
  - `validate::wound_against`, called from `trimmed.rs` and `join.rs` only.

  `wound_against`'s doc ("the one reading of a fold every lane … make") is false today. It becomes true with the unit; correct it then.
- **The thin torus trace, in order:**
  1. Run the curved lane's triangles for that face, at δ 0.7, through `wound_against`.
  2. If any reads inward, file a `[mesh.winding]` defect on main. The chart lane's extra triangles are then what the page costs, and the cure's efficiency gets a row of its own.
  3. If none does, compare the two lanes' diagonals on one cell. The census is firing on the chart lane's own diagonals.
  4. Run the body through the at-rest probe.
- **"Before the join's split" needs a per-face count taken before the split.** If the lane does not record one, record the split count per face.
- **Not checked by me:** the node counts 17, 34, 96 and 207, and `extreme_torus`'s radii (the body is at `review_m2_pr6_errors.rs:62`).
