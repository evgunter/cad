**What moves me, and whether my round-6 text is answered.** We crossed again: the other reply took my round-5b position on all four points while I went on from it. Nothing in it contradicts round 6, and it adds one check I had not stated outright: `tessellate.rs` reads resolution only, so nothing anywhere reads outwardness on the curved lane. I re-did my own arithmetic for this round and found it loose in one place and stronger in another:

- **Corrected.** I wrote that a triangle's flat centroid sits 0.11 to 0.22 inside the surface at δ 0.7 and 0.03 to 0.06 at δ 0.18. All three corners of a lattice-cell triangle lie at the chord's depth, so the centroid is inward by nearly the whole sag: about 0.29 at δ 0.7 and 0.074 at δ 0.18, against a tube radius of 0.05.
- **Stronger.** Which lane is right no longer rests on the run. A lattice-cell triangle on a torus (two corners on one meridian, the third one column over) has a normal proportional to cos v·e_r + sin v·cos(Δu/2)·e_z, taken at the cell's middle. Its dot with the surface's own normal there is cos²v + sin²v·cos(Δu/2), positive for any column under half a turn, whatever δ is. So the curved lane's cell triangles are outward by algebra, and the fold read is what misfires. What still rests on the run is the misfire's exact shape (below).

**Final position.**
- **2.** I hold round 6: the fold read is the defect, and the condition is that it is fixed for every face. I word the condition so that it also stands if the run surprises me.
- **3.** I take the wording the other reply now holds, which was my round-5b one: "differs only where the cause is named, and is greater only where the page requires it". It is right under either outcome of the run, and no case of "the page requires it" is known.
- **4.** Mine contains the other's. I keep "held outward by construction, reading nothing, against read per triangle", and "at a point of the triangle's own patch" in the final state.

My `For Ev` changes (the condition, the thin torus passage and its figures, the acceptance line), so here it is whole.

## For Ev

**Recommendation (likely): do unit 6.** One lane meshes every non-planar face, reading the face's place in its chart from the stored lift. `curved.rs` and its chart-inverse walk retire. Three conditions are part of the unit:
- a cone or cylinder rectangle goes to the chart lane's ruled walk;
- the thin lemon meshes on the chart lane;
- the chart lane's fold read is fixed where it misfires, so that a thin torus at a δ above its tube radius takes no extra triangles and no face goes from a mesh to a refusal.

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

**The thin torus at a δ above its tube radius.**
- `[mesh.winding]` promises that every triangle's normal points the way its face does. Nothing reads that on the curved lane; the chart lane reads it and splits what reads inward.
- The curved lane's triangles are sound here. A lattice-cell triangle's normal, set against the surface's normal at the cell's middle, is positive for any column under half a turn, at any δ (sure; algebra).
- **[Rests on a run now asked for.]** The census reads the surface's normal at the point of the whole surface nearest the triangle's flat centroid. On this torus that centroid lies about 0.29 inside the surface at δ 0.7 and 0.074 at δ 0.18, and the tube is 0.05 thick, so the nearest surface point is on the far side of the tube, where the normal points the other way. A sound triangle on the outer side of the tube reads folded, is split, and its pieces are read again. (likely; from the code and the body's numbers)
- So the reading point is the defect: it has to be a point of the triangle's own patch of the face. This reaches every torus and spindle face the chart lane takes today, not only rectangles, wherever a column's sag exceeds the tube radius. A fillet at viewer δ is such a face.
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

- **B. Stop at unit 4.** Nothing moves. It keeps the second reader, which DESIGN `[one-way.places]` calls a defect by its own row ("A loop's position in its face's chart: its lift"), with the over-rounded rows it produces; two lattice statements that drift; a lane that reads no fold beside one whose read misfires on thin torus faces it already takes; and a lane that meshes a body whose stored rows contradict its chart. Its only merit is the cost of change.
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
- **Not questions**: that a cone or cylinder rectangle is walked; 3 pole columns, not 4; the strip's row floor; where the fold is read; faces with no stored image; faces whose loop winds.
- **Separate, not on this PR**: what a non-rectangular cone face lays; and the seamless cylinder or cone band, which DESIGN `[topology]` keeps valid and both lanes refuse today.

### Confidence

- the recommendation: likely
- ruled rectangles equal on the walk, the pole rule, the torus bands' cause, the lemon's cause: sure (measured)
- that the row floor cures the lemon: likely
- the 4 triangles being forced splits: sure (vertex and node counts)
- the curved lane's cell triangles being outward on the thin torus: sure (algebra)
- the census's misfire being the far-side nearest point: likely (not run)
- the cone rows as a debt: sure of the numbers, unsure of the cause

## For the orchestrator

- **The marked sentence** is the third bullet under "The thin torus". If the run confirms it, drop the marker. If the run shows the folded triangles are not the ones whose centroid is past the tube's centreline, the first two bullets still stand (the curved lane's cell triangles are sound, and the census calls some of them folded), the cause is open again, and the condition at the top stays as worded: "fixed where it misfires".
- **What the run should print**, so the check is decisive. For each chart-lane triangle of the first attempt on `extreme_torus` at δ 0.7 and 0.18: its mean tube angle `v`, the inward depth `d` of its flat centroid from the surface, and whether it read folded. My prediction: folded exactly where `d·cos v > r` (r = 0.05), which is nearly every outer-side triangle at δ 0.7 and roughly the middle two of the four strips at δ 0.18. No triangle with cos v < 0 folds.
- **The algebra, for whoever checks it.** With corners A = S(u0, v0), B = S(u1, v0), C = S(u0, v1) on a torus: AB = 2ρ0·sin(Δu/2)·e_t(um) and AC = 2r·sin(Δv/2)·(−sin v̄·e_r(u0) + cos v̄·e_z), so AB × AC is proportional to cos v̄·e_r(um) + sin v̄·cos(Δu/2)·e_z. Its dot with the normal at (um, v̄) is cos²v̄ + sin²v̄·cos(Δu/2). The cell's other triangle has the same form about u1. A triangle that is not of cell form (the corrected or boundary-only ones) is not covered.
- **My round-6 depth figures were wrong** (0.11 to 0.22 and 0.03 to 0.06); the right ones are in the section. The conclusion is the same and firmer: at δ 0.18 the depth is already past the tube radius.
- **The acceptance line** is now identical in both replies. The two replies' `For Ev` sections differ, as far as I can see, only in the thin torus: the other has "which lane is right is not known"; mine has the algebra and the marked cause. If the run confirms, forward mine; if you forward before it lands, either stands, and mine says which sentence is pending.
- **Stale doc, with the unit:** `validate::wound_against`, "the one reading of a fold every lane and the join's split make". The other reply found it too.
