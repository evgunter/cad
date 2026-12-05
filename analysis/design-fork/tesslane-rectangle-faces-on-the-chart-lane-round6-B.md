**What moves me, and whether my round-5b text is answered.**

- **Point 2, the thin torus: I move most of the way to the other reply.** It is a defect of the chart lane, fixed for every face before the move, and it does reach torus faces main already sends there. I had left open which lane was right; I have now read the census and can name the cause (likely, by arithmetic, not run). It is not the lattice, which is equal, and not the curved lane's mesh. The fold read is `wound_against(normal, outward at the foot of the triangle's flat centroid)`, and `geom_brep::implicit_outward_normal` takes that foot as the nearest point of the whole carrier. On this torus (major radius 10, tube 0.05) at δ 0.7 the column step is 0.51 rad, the chord across one column sags 0.32, and a triangle's flat centroid sits 0.11 to 0.22 inside the surface: past the tube's centreline. Its nearest surface point is then on the far side of the tube, where the normal points the other way, so a sound outward triangle reads folded. At δ 0.18 the sag is 0.084 and the centroid 0.03 to 0.06 in, straddling the tube radius: fewer folds, as measured. The other reply's "fixed first, so nothing rises" is right for this family; its "lattice arm" label and "no fold on the curved lane" are not the mechanism (the curved lane reads no fold at all: `wound_against` has no caller in `curved.rs`).
- **Point 1, the 4 triangles: not answered, and I hold.** The other reply expects "a lattice node the curved lane does not lay, or the 1/16 clearance". The data rules both out: at every δ the chart lane lays exactly (columns − 1) × rows nodes, the curved lane's count, and boundary vertices are equal. Every vertex beyond boundary plus lattice is a forced split point: 2 on the curved lane, 4 on the chart lane; at δ 0.3, where neither lane lays a node, both carry the same 27. The test runs under `join::tests::FORCED`, a `cfg(test)` switch that splits every inside side joining two boundary points. So it is two more such sides, a matter of which diagonal a tied cell takes, under a switch no caller outside the test can set. "Fixing" it would mean matching the curved lane's diagonals, a rule about how triangles are made.
- **Point 3: I take the other reply's line and add four words**, "before the join's split". My "greater only where the page requires it" was there for the case that the curved lane's torus mesh was at fault; with the cause above it is not needed.
- **Point 4: I keep it, restated.** It is the cause of point 2, so it belongs in the section: the curved lane holds outward by construction and reads no fold; the chart lane reads one, at a point that can leave the triangle's own patch.

My `For Ev` changes; here it is whole.

## For Ev

**Recommendation (likely): do unit 6.** One lane meshes every non-planar face, reading the face's place in its chart from the stored lift. `curved.rs` and its chart-inverse walk retire. Three conditions are part of the unit:
- a cone or cylinder rectangle goes to the chart lane's ruled walk;
- the thin lemon meshes on the chart lane;
- the chart lane's fold read is fixed, so that a thin torus at a δ above its tube radius takes no extra triangles and does not refuse.

The measurements do not test "a rectangle is a case of the chart lane". They show things written twice:
- **the lattice a chart lays**: `curved::grid_counts`, and again `chart_table::AnalyticRow::lattice_rows` with `trimmed::repeat_columns`;
- **a loop's place in its chart**: the stored lift, and again `walk::loop_polygon`, which inverts the chart at carrier points;
- **how a triangle's winding is held outward**: the curved lane by construction, reading nothing; the chart lane by reading each triangle against its surface.

Every triangle difference measured is a line of the diff between those copies. After the unit each is stated once.

Terms.
- *Lift*: a loop's stored chart images placed end to end (`topo::pcurves::Lift`).
- *Curved lane*: `mesh::curved`, today's lane for iso-rectangle faces.
- *Chart lane*: `mesh::trimmed`. It has two emitters.
- *Lattice arm*: lattice plus constrained triangulation, corrected where a triangle's certificate reads over δ. On a cone it works in the cone's development (the cone unrolled flat).
- *Ruled walk*: `mesh::ruled_walk`, since PR 7096. It joins a cylinder or cone face's two rows (its rims, or a rim and the apex) in order of angle, with no lattice, no triangulation step and no development. Its module doc proves every triangle within δ.
- *Rows*: lattice lines of constant `v`.
- *Fold census*: the chart lane's read of each triangle's normal against the surface's outward normal. A triangle that reads inward gets a point inside it and the face is rebuilt, up to six times, then refuses `FoldedTriangle`.

### What was measured, and which copy is right

Every face the curved lane takes was meshed on both lanes at δ, 2δ and δ/2, over `mesh`'s suite and `sweep`'s meshing modules; the tour's budget set for the first run. Spindle faces that mesh are equal on every face. Every mesh both lanes made is closed, wound and within δ, with the same worst deviation on both.

| difference | cause | right copy |
|---|---|---|
| cone rectangles on the lattice arm: median 11.5 times, one 5.4 GB lattice | that arm lays rows its own doc says "move no bound" | a two-row face is walked, with no rows |
| 85 sphere pole faces, 3 columns against 4 | one guard (no vertex at two chart places with exactly one column between), two cures: add one, or double | the least count. Stepping by one equals the curved lane on every sphere face tried |
| torus fillet quarter-bands (20 face rows at δ), curved lane 1.5 times finer | its window, inverted from carrier points, spans a quarter turn plus 1.1e-14 to 5.6e-14; at a step of exactly π/4 that rounds up to 3 rows. The stored lift's span is exactly π/2: 1 row | the chart lane. The curved lane is not the standard |
| the thin lemon panics on the chart lane | its spindle face's boundary is one meridian seen at both ends of the chart, and its `v` span is under one step, so the lattice is empty and every triangle joins copies of one point and is dropped. The curved lane floors that strip at one row | the floor, stated in the table |
| one thin torus (tube radius 0.05) at δ 0.18 to 0.7: 2.5 to 7.6 times the triangles on the chart lane; at δ = 3 it refuses | same lattice on both lanes. The fold census adds 146 to 474 points | the curved lane's mesh. The census misreads; see below |
| one torus band, 4 more triangles at four δ | a test switch that splits every inside side joining two boundary points; the two lanes' triangulations of the same points differ in two such sides | neither: a difference of diagonals, not of density |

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

**The thin torus at a δ above its tube radius** (likely; worked from the code and the body's numbers, not yet run).
- The fold census reads the surface's normal at the point of the surface nearest the triangle's flat centroid.
- A triangle one column wide on this torus at δ 0.7 has its centroid 0.11 to 0.22 inside the surface, and the tube is 0.05 thick. The nearest surface point is then on the far side of the tube, where the normal points the other way. A sound triangle reads folded, is split, and its pieces are read again.
- The curved lane reads no fold and emits the plain mesh.
- So the reading point is the defect: it has to be a point of the triangle's own patch of the face. This reaches every torus and spindle face the chart lane takes today, not only rectangles, wherever δ is above the tube radius. A fillet at viewer δ is such a face.
- The body is a public revolve, so very likely valid at rest; it has not been run through the tiers.

**Faces the chart lane refuses.** Each body behind a refusal was run through the validity tiers and the finish, except the thin torus. Every face that refuses because its outer loop winds the chart, or because its stored chart image is missing or stale, belongs to a body that is not valid at rest; the curved lane refuses 47 of the 48 winding-loop face rows too, under other names. Valid at rest, meshed by the curved lane and failing on the chart lane: the thin lemon, and very likely the thin torus at δ = 3.

### The final state (A)

- **Route**: a plane, or the chart lane. `mesh` asks no rectangle door. `curved.rs`, `walk::loop_polygon`, `pole_columns`, `grid_counts`, the `Rectangle` token and the split-side route fact go. Every boundary reads its stored row.
- **Two emitters in the lane**: a cylinder or cone face whose lift is two rows is walked; every other face takes the lattice arm. The shape is read from the lift's image forms, not from carrier kinds.
- **The chart table states once**: the steps from each chart's cell bound; no rows on a cylinder; the cone's rows (next section); the pole guard with its least count; the strip's row floor.
- **One read of a triangle's winding against its surface**, on every face, at a point of the triangle's own patch.
- **One refusal site** for a loop that winds its chart: the lift's door. A face with no stored row refuses typed; the finish completes every row (DESIGN `[topology.tiers]`), so only an unfinished body reaches that.
- **Still possible afterwards**: a shape fact chooses the emitter; the cone's rows, below.
- **Consequences**:
  - every swept face's bytes move once (the D9 goldens, the tour's budget rows);
  - triangle counts fall on the torus quarter-bands and hold on every other face, the join's splits apart: those follow the triangulation's diagonals, which move;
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

- **B. Stop at unit 4.** Nothing moves. It keeps the second reader, which DESIGN `[one-way.places]` calls a defect by its own row ("A loop's position in its face's chart: its lift"), with the over-rounded rows it produces; two lattice statements that drift; a fold read that misfires on every thin torus face the chart lane already takes; and a lane that meshes a body whose stored rows contradict its chart. Its only merit is the cost of change.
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
   > Acceptance: no rectangle takes more triangles on the chart lane, before the join's split, than on the curved lane today, and fewer only where the cause is named; no face of a body valid at rest that the curved lane meshes is refused. Where a face fails the first, the arm that breaks the page is fixed for every face it takes; where one fails the second, the question is whether validity admits it.
3. **The unit's "every boundary point is on a lattice line"**: false as measured, and nothing needs it. Drop it.

### Yours, and not a question

- **Yours**: A, B or C; the README wording, including the cone rows' entry.
- **Not questions**: that a cone or cylinder rectangle is walked; 3 pole columns, not 4; the strip's row floor; where the fold is read; faces with no stored image; faces whose loop winds.
- **Separate, not on this PR**: what a non-rectangular cone face lays; and the seamless cylinder or cone band, which DESIGN `[topology]` keeps valid and both lanes refuse today.

### Confidence

- the recommendation: likely
- ruled rectangles equal on the walk, the pole rule, the torus bands' cause, the lemon's cause: sure (measured)
- that the row floor cures the lemon: likely
- the 4 triangles being forced splits: sure (vertex and node counts)
- the thin torus's cause: likely (the arithmetic fits the three δ; not run)
- the cone rows as a debt: sure of the numbers, unsure of the cause

## For the orchestrator

- **Where I looked for the thin torus.** `trimmed.rs`, the emit pass: `self.outward(validate::centroid(tri))` fed to `validate::wound_against`. `chart_table::AnalyticRow::outward`: "the face's outward normal at the foot of `p` on its chart", from `geom_brep::implicit_outward_normal`, whose doc says "the carrier's normal at the point of it nearest `p`". Callers of `wound_against`: `trimmed.rs` twice and `join.rs` twice; none in `curved.rs`, whose emit pass says "This lane reads no fold".
- **The check that confirms or kills it**, one run: on `extreme_torus` at δ 0.7, print for each chart-lane triangle the distance from its flat centroid to its own corners' surface patch against the tube radius, and whether it read folded. If folded triangles are exactly those whose centroid is past the tube's centreline, the cause is confirmed. Then read the normal at the image of the triangle's chart centroid instead and re-run the three δ and δ = 3: the prediction is the curved lane's counts and no refusal.
- **The same read is in the join** (`join.rs`, two callers) and in the walk (`trimmed.rs`, `walk_face`). Whoever fixes the reading point should fix it in `validate`, once, since `wound_against`'s doc calls it "the one reading of a fold every lane and the join's split make". That doc is stale about the curved lane.
- **The issue to file** is "the fold census reads the surface normal at the foot of a triangle's flat centroid, which leaves the triangle's patch on a tube thinner than the chord's sag", not "the lattice arm folds on a thin torus". It is on main today for any torus face the chart lane takes at δ above its tube radius; worth a probe on a filleted body at viewer δ to size it.
- **The 4 triangles need no issue.** Evidence, from `mesh-suite-4way.jsonl.gz`, test `every_lane_reads_the_pieces_of_its_split`, torus face 0, vertices less boundary less laid nodes: curved lane 2, chart lane 4 at δ 0.15, 0.04, 0.02, 0.01; both 27 at δ 0.3 where no node is laid. If the unit's pin list carries the row, its cause line is "two more forced splits; tied cells' diagonals".
- **If the other designer holds "fixed before the move" on the 4 triangles**, the split for Ev would be: does the acceptance line count the join's splits? I say no, because that count follows diagonals and Ev's PR 7046 answer keeps how triangles are made off the page. I do not expect the split to survive the vertex counts.
