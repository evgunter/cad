## Two decisions

**1. Unit 6: does every curved face go to one lane?** Today an analytic face whose boundary is four iso lines of its chart (a "rectangle": a bare cylinder wall, a sphere band, a fillet's torus patch) is meshed by its own lane, `mesh::curved`, and every other curved face by the chart lane, `mesh::trimmed`. Unit 6 retires the first.

- **A (recommended by both designers, and by me): do it.** A cylinder or cone rectangle goes to the chart lane's ruled walk; every other rectangle to its lattice. Measured per face over the mesh and sweep suites at δ, 2δ and δ/2: triangle counts are equal on every cylinder, cone and spindle rectangle, equal on spheres once one guard is cured the cheaper of its two ways, and lower on 20 fillet bands where the old lane rounds a quarter turn plus 6·10⁻¹⁴ up to a third row. Three defects of the chart lane are fixed with the unit, for every face it takes: a strip it lays no row on (the thin lemon), a fold check that misreads on a tube thinner than δ, and an allocation abort to trace.
- **B: stop at unit 4.** Nothing moves. It keeps two statements of the lattice a chart lays, a second reader of where a loop sits in its chart, and the fold misread on the torus faces the chart lane already takes.
- **C: A, plus a kept rectangle emitter as a fast path.** Sphere, torus and spindle rectangles take 1.1 to 1.5 times the wall time on the chart lane; C buys that back with a third emitter and a rectangle test in the route. Both designers lean against it now; it can be added later with a measurement in hand.

**2. The wording of `[mesh.sizing]`** (`crates/mesh/README.md`, your page). This PR's diff makes three edits, all true of the code today:

- The rule's sentence stops naming lanes: "Each chart's lattice step comes from the bound on a triangle inside one cell of that lattice, the coarsest the bound allows at δ."
- `MAX_CORRECTION_ROUNDS` drops "on the trimmed and the curved lane".
- A new entry under the mesher's other constants, **quality, and a debt**: the rows a cone face's lattice lays. No cell bound asks for them (a cone is straight along a ruling), so without the entry the rule would read as covering lattice lines it does not. They cannot simply go: with them off, 98 of 249 non-rectangular cone cells refuse with the correction's rounds spent. What such a face should lay is a design question of its own, not asked here.

The alternative the designers weighed and dropped: add "no step along a ruling" to the rule. The measurement above is why not.

One sentence of the page waits for the build: the rim-chord bullet still names the curved lane's own reader, which exists until unit 6 lands. Its replacement is written in the unit file ("The image is the face's stored row, whose speed is `geom_brep::Pcurve::speed_bound`.") and lands with the code it describes.

## Also in the diff (agent-written text, not ratified)

- The unit's stopping rule ("if the chart lane cannot match the curved lane's density on rectangles, stop at unit 4") becomes an acceptance line. The old rule made the curved lane the standard, which it is not on the fillet bands:
  > A rectangle's triangle count before the join's split differs from the curved lane's today only where the cause is named, and is greater only where the page requires it; no face of a body valid at rest that the curved lane meshes is refused. Where a face fails the first, the arm that breaks the page is fixed for every face it takes; where one fails the second, the question is whether validity admits it.
- The unit's "every boundary point is on a lattice line" goes: false as measured, and nothing needs it.

## Not asked

Decided by the measurement and built with the unit unless you object: ruled rectangles are walked; 3 pole columns, not 4; a one-row floor for a strip on one meridian; the fold check reads the normal at a point of the triangle's own patch; a loop that winds its chart refuses in one place.

Off this question: what a non-rectangular cone face lays; the seamless cylinder or cone band, which DESIGN `[topology]` keeps valid and both lanes refuse today.

## One thing not yet run

The fold misread on the thin torus is a cause read from the code and checked by arithmetic (both designers: likely). The run that confirms or kills it is with the measuring lane; this body is updated when it reports. It does not move decision 1 or 2: either way it is a defect of the chart lane on faces it already takes.

## Where the evidence is

`work/tesslane/rectangle-faces-move-to-the-chart-lane.md` has the per-chart table and the unit's conditions; `work/tesslane/log.md` (2026-12-05) has the measurement's history, corrections and the orchestrator's misses; the tables and data are on `tesslane/rectangle-measure` under `measure/rectangle-lanes/` (it does not merge).

## The designers

Two designers, weighed per `docs/DESIGN-FORK-PROTOCOL.md`. They agree on every point. Each section below is that designer's last full text, verbatim. The two quote different wordings of the acceptance line's first clause: they swapped sides on that sentence three times, each says it accepts either, and the unit file carries the one above.

Inside the sections, "A", "B" and "C" name the three answers to decision 1, not the designers.

### Designer A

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

### Designer B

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

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01BJC3B1cF4p5C8uaoTcK91p
