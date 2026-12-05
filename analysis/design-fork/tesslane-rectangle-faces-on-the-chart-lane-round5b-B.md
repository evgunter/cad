This changes more than one sentence of my section, so it is below, whole. What I found on the two families, from the data file and the tree:

- **The second family (4 more triangles) is measured under a test hook.** `join::tests::every_lane_reads_the_pieces_of_its_split` runs with `join::tests::FORCED` on, which splits every inside side that joins two boundary points, "as if every face across made it". The data shows exactly that: both lanes lay the same lattice nodes (17, 34, 96, 207), the curved lane's patch has 2 vertices beyond boundary plus lattice and the chart lane's has 4, and each forced split adds one vertex and two triangles. So the chart lane's triangulation of the same points has two more such sides. That is a difference of diagonals, which the unit moves anyway, and not of density. Its real content: after the join's split a face's count depends on its diagonals, so "counts hold" was too strong and the acceptance line needs a clause.
- **The first family is not the lattice either, and it is a real finding.** The body is the suite's `extreme_torus` (major radius 10, tube radius 0.05, a public revolve), meshed at δ of 0.18 to 0.7: 3.6 to 14 times the tube radius. Both lanes lay the same 13 to 25 columns and 3 rows. The chart lane then reads each triangle's normal against the surface's outward normal and splits every triangle that reads inward (its "fold census"), adding 146 to 474 points. `curved.rs` says of itself "This lane reads no fold". So the two lanes differ in a third thing, which no section named: whether a triangle's winding is read against the surface. At δ = 3 the same body is the one that refuses `FoldedTriangle`. Not traced: whether the curved lane's mesh of that face holds triangles the census would call folded.

## For Ev

**Recommendation (likely): do unit 6.** One lane meshes every non-planar face, reading the face's place in its chart from the stored lift. `curved.rs` and its chart-inverse walk retire. Three conditions are part of the unit:
- a cone or cylinder rectangle goes to the chart lane's ruled walk;
- the thin lemon meshes on the chart lane;
- the thin torus at a δ above its tube radius is traced, and does not go from a mesh to a refusal.

The measurements do not test "a rectangle is a case of the chart lane". They show things written twice:
- **the lattice a chart lays**: `curved::grid_counts`, and again `chart_table::AnalyticRow::lattice_rows` with `trimmed::repeat_columns`;
- **a loop's place in its chart**: the stored lift, and again `walk::loop_polygon`, which inverts the chart at carrier points;
- **whether a triangle's winding is read against its surface**: the chart lane reads it per triangle and cures it; the curved lane does not read it.

Every triangle difference measured is a line of the diff between those copies. After the unit each is stated once.

Terms.
- *Lift*: a loop's stored chart images placed end to end (`topo::pcurves::Lift`).
- *Curved lane*: `mesh::curved`, today's lane for iso-rectangle faces.
- *Chart lane*: `mesh::trimmed`. It has two emitters.
- *Lattice arm*: lattice plus constrained triangulation, corrected where a triangle's certificate reads over δ. On a cone it works in the cone's development (the cone unrolled flat).
- *Ruled walk*: `mesh::ruled_walk`, since PR 7096. It joins a cylinder or cone face's two rows (its rims, or a rim and the apex) in order of angle, with no lattice, no triangulation step and no development. Its module doc proves every triangle within δ.
- *Rows*: lattice lines of constant `v`.
- *Fold census*: the chart lane's read of each triangle's normal against the surface's outward normal; a triangle that reads inward gets a point inside it and the face is rebuilt, up to six times, then refuses `FoldedTriangle`.

### What was measured, and which copy is right

Every face the curved lane takes was meshed on both lanes at δ, 2δ and δ/2, over `mesh`'s suite and `sweep`'s meshing modules; the tour's budget set for the first run. Spindle faces that mesh are equal on every face. Every mesh both lanes made is closed, wound and within δ, with the same worst deviation on both.

| difference | cause | right copy |
|---|---|---|
| cone rectangles on the lattice arm: median 11.5 times, one 5.4 GB lattice | that arm lays rows its own doc says "move no bound" | a two-row face is walked, with no rows |
| 85 sphere pole faces, 3 columns against 4 | one guard (no vertex at two chart places with exactly one column between), two cures: add one, or double | the least count. Stepping by one equals the curved lane on every sphere face tried |
| torus fillet quarter-bands (20 face rows at δ), curved lane 1.5 times finer | its window, inverted from carrier points, spans a quarter turn plus 1.1e-14 to 5.6e-14; at a step of exactly π/4 that rounds up to 3 rows. The stored lift's span is exactly π/2: 1 row | the chart lane. The curved lane is not the standard |
| the thin lemon panics on the chart lane | its spindle face's boundary is one meridian seen at both ends of the chart, and its `v` span is under one step, so the lattice is empty and every triangle joins copies of one point and is dropped. The curved lane floors that strip at one row | the floor, stated in the table |
| one thin torus (tube radius 0.05) at δ 0.18 to 0.7: 2.5 to 7.6 times the triangles on the chart lane; at δ = 3 it refuses | same lattice on both lanes. The fold census adds 146 to 474 points; the curved lane reads no fold | not known. See below |

**Cone and cylinder rectangles on the ruled walk.** A cone is straight along its rulings, and `AnalyticRow::steps` says so for both lanes: no step along `v`. The chart lane already has the walk for that shape; today the route hands it only a rectangle whose straight side holds a point, and a bare rectangle is that face with no such point. Measured at δ, counting every repeat of a body:

| suite | chart | meshed on both | walk's triangle count equals the curved lane's |
|---|---|---|---|
| `mesh` | cylinder | 4,671 | 4,671 |
| `mesh` | cone | 1,105 | 1,105 |
| `sweep` | cylinder | 3,033 | 3,033 |
| `sweep` | cone | 210 | 210 |

- The same holds at 2δ and δ/2. No face refuses on the walk where the curved lane meshes it; the two short cone bands the lattice arm refused mesh on the walk.
- The walk declines one face, a one-seam cone that the curved lane refuses as well.
- The walk takes 0.29 to 0.46 of the curved lane's time.
- The lattice arm with its cone rows switched off equals the curved lane on 597 of 643 distinct cone rectangles, keeps a fold-guard row on 44 and refuses 2. So the walk is the right emitter for this shape, as unit 4c found on split-side faces.

**The thin torus at a δ above its tube radius.** This is the one difference whose right copy I cannot name.
- The body is a public revolve, so very likely valid at rest (not run through the tiers). The δ is in use: the README says the viewer asks for every body at a δ far above its size.
- `[mesh.winding]` promises, on every lane, that a triangle's normal points the way its face does. The chart lane reads that against the surface and cures it. The curved lane does not read it.
- So either the curved lane's 104 triangles include some that point inward, and it breaks the page's promise today where nothing reads it; or the census fires on triangles that are sound, and its cure is the defect. Not traced.
- Either way the cure is costly here (hundreds of points for a face of a hundred triangles) and ends in a refusal at δ = 3. The unit traces it before it lands. If the curved lane's mesh is the one at fault, that is a defect on main the move exposes, and what a face this thin lays at such a δ is a small design question of its own.

**Faces the chart lane refuses.** Each body behind a refusal was run through the validity tiers and the finish, except the thin torus. Every face that refuses because its outer loop winds the chart, or because its stored chart image is missing or stale, belongs to a body that is not valid at rest; the curved lane refuses 47 of the 48 winding-loop face rows too, under other names. Valid at rest, meshed by the curved lane and failing on the chart lane: the thin lemon, and very likely the thin torus at δ = 3.

### The final state (A)

- **Route**: a plane, or the chart lane. `mesh` asks no rectangle door. `curved.rs`, `walk::loop_polygon`, `pole_columns`, `grid_counts`, the `Rectangle` token and the split-side route fact go. Every boundary reads its stored row.
- **Two emitters in the lane**: a cylinder or cone face whose lift is two rows is walked; every other face takes the lattice arm. The shape is read from the lift's image forms, not from carrier kinds.
- **The chart table states once**: the steps from each chart's cell bound; no rows on a cylinder; the cone's rows (next section); the pole guard with its least count; the strip's row floor.
- **One read of a triangle's winding against its surface**, on every face.
- **One refusal site** for a loop that winds its chart: the lift's door. A face with no stored row refuses typed; the finish completes every row (DESIGN `[topology.tiers]`), so only an unfinished body reaches that.
- **Still possible afterwards**: a shape fact chooses the emitter; the cone's rows, below.
- **Consequences**:
  - every swept face's bytes move once (the D9 goldens, the tour's budget rows);
  - triangle counts fall on the torus quarter-bands. They hold on every other face measured except the thin torus above, and except where the join splits a side two faces both make: that count follows the triangulation's diagonals, which move (seen once, under a test switch that forces every such split: 4 triangles);
  - cylinder and cone rectangles take under half the wall time; sphere, torus and spindle rectangles take 1.1 to 1.5 times.
- **Reversible**: nothing a body stores changes.

### The cone's rows on faces that are not rectangles

Not this unit's to fix, but the page must say what they are.
- They are not sizing. Along a ruling the cone's bound needs no step.
- They cannot simply go. With them off and the correction on, 98 of 249 such cells at δ refuse typed, each with the correction's six rounds spent. No face meshed past δ either way.
- They are far too many. Where the rowless face does mesh, faces through the apex take 4% of the triangles the rows give.
- A likely cause, not measured for cones: the lattice arm triangulates a cone unrolled flat, and the cylinder's own measurement showed that plane losing to a column-strip plane with the same refusals.
- So they belong on the page as *quality, and a debt*, beside `BOUNDARY_CLEARANCE`, until a design pass of their own says what such a face lays.

### The other answers

- **B. Stop at unit 4.** Nothing moves. It keeps the second reader, which DESIGN `[one-way.places]` calls a defect by its own row ("A loop's position in its face's chart: its lift"), with the over-rounded rows it produces; two lattice statements that drift; a lane that reads no fold; and a lane that meshes a body whose stored rows contradict its chart. Its only merit is the cost of change.
- **C. A, plus a kept rectangle emitter as a fast path** for sphere and torus rectangles. Same counts; recovers the 1.1 to 1.5 times; brings back a rectangle test in the route. It can be added after A with a measurement in hand. I lean A.

### Text I would change

1. **`crates/mesh/README.md`** (yours, the S29 `[ev]` commits). The rule stands.
   - "Each lane (curved, trimmed, NURBS) chooses its grid step from the bound on a triangle inside one cell of its grid" becomes "Each chart's lattice step comes from the bound on a triangle inside one cell of that lattice".
   - The rim-chord bullet reads the face's stored row (`Pcurve::speed_bound`) for every face.
   - `MAX_CORRECTION_ROUNDS` drops "on the trimmed and the curved lane".
   - Under the mesher's other constants, add:
     > **quality, and a debt:** the lattice arm's rows on a cone face it does not walk (`AnalyticRow::lattice_rows`, graded by `trimmed::reach_graded` at `GAP_TURNS`). They are not sizing: a cone's cell bound reads no extent along a ruling, and the rows move no bound. They shape the triangulation so that the correction ends inside its budget. Measured without them: about four in ten such faces refuse typed with the budget spent, and of the rest those through or near the apex mesh at a small share of the triangles. They go when a cone face meshes without them.
   - The page then names no lane, which fits your answer on PR 7046 as the unit 4c file records it.
2. **The unit's stopping rule** ("if the chart lane cannot match the curved lane's density on rectangles, stop at unit 4"; agent-written, no words of yours found on it). It makes the curved lane the standard, which it is not on the torus bands. Replace it with:
   > Acceptance: a rectangle's triangle count before the join's split differs from the curved lane's today only where the cause is named, and is greater only where the page requires it; no face of a body valid at rest that the curved lane meshes is refused. Where a face fails the first, the arm that breaks the page is fixed for every face it takes; where one fails the second, the question is whether validity admits it.
3. **The unit's "every boundary point is on a lattice line"**: false as measured, and nothing needs it. Drop it.

### Yours, and not a question

- **Yours**: A, B or C; the README wording, including the cone rows' entry.
- **Not questions**: that a cone or cylinder rectangle is walked; 3 pole columns, not 4; the strip's row floor; faces with no stored image; faces whose loop winds.
- **Separate, not on this PR**: what a non-rectangular cone face lays; what a face thinner than δ lays, if the thin torus's trace shows the curved lane's mesh at fault; and the seamless cylinder or cone band, which DESIGN `[topology]` keeps valid and both lanes refuse today.

### Confidence

- the recommendation: likely
- ruled rectangles equal on the walk, the pole rule, the torus bands' cause, the lemon's cause: sure (measured)
- that the row floor cures the lemon: likely
- the 4 extra triangles being the forced split's: sure of the mechanism (vertex and node counts), not traced to the two sides
- the thin torus: sure that the lattice is equal and the fold census adds the points; unsure which lane is right
- the cone rows as a debt: sure of the numbers, unsure of the cause

## For the orchestrator

- **Where I looked.** `join.rs`, the `#[cfg(test)]` block under `tests::FORCED` in the census ("every side every face has inside is split, as if every face across made it"), and the test's `forced(&body, delta)` calls, whose δ (0.02, 0.3) and their halves and doubles are the rows in the data. `review_m2_pr6_errors.rs`, `extreme_torus` (radii 10 and 0.05). `trimmed.rs`, "THE WINDING CENSUS", and `validate::wound_against` (the triangle's normal against the face's outward normal at its centroid). `curved.rs`, the emit pass: "This lane reads no fold."
- **The trace the third condition needs**, in order:
  1. run the curved lane's 104 triangles at δ 0.7 through `wound_against`, to see whether any reads inward;
  2. if some do, the curved lane breaks `[mesh.winding]` on main at that δ: file it, and the chart lane's extra triangles are the page's cost, with the cure's efficiency a row of its own;
  3. if none does, the census fires on the chart lane's own diagonals. A uniform lattice's cells are ties for a Delaunay step, so the diagonal is whatever the insertion order gives; compare the two lanes' diagonals on one cell.
  Then run the body through the at-rest probe.
- **The acceptance line** changed in two places for this: "before the join's split", and "greater only where the page requires it". If per-face counts before the split are not recorded, say "apart from the join's splits" and have the lane record the split count per face.
- **`[mesh.winding]`** says the winding is read "for every triangle of every face, on every lane". Whether that read is of resolution only on the curved lane, with outward left to the lane, I did not trace; `validate.rs` says of one public check that "outward is not read here". If so, the page promises more than the curved lane checks, which is one more reason for one lane and not a change to the page.
- **The 2 more forced-split sides** on the bored ball's wall are untraced. They matter only if a natural run shows a count moved by the join; none in `mesh` or `sweep` does at δ.
