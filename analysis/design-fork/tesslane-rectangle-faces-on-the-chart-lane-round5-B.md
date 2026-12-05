No figure on the sheet contradicts my section. One phrase of mine was loose: I wrote that the curved lane's torus window lands "an ulp" over a quarter turn; measured, it is 1.1e-14 and 5.6e-14 over. The section below says so. The walk's count, the lemon's cause and the torus cause are now written as measured, and the walk's time changes one consequence (ruled rectangles get faster, not slower).

## For Ev

**Recommendation (likely): do unit 6.** One lane meshes every non-planar face, reading the face's place in its chart from the stored lift. `curved.rs` and its chart-inverse walk retire. Two conditions are part of the unit: a cone or cylinder rectangle goes to the chart lane's ruled walk, and the thin lemon meshes on the chart lane.

The measurements do not test "a rectangle is a case of the chart lane". They show two things written twice:
- **the lattice a chart lays**: `curved::grid_counts`, and again `chart_table::AnalyticRow::lattice_rows` with `trimmed::repeat_columns`;
- **a loop's place in its chart**: the stored lift, and again `walk::loop_polygon`, which inverts the chart at carrier points.

Every triangle difference measured is a line of the diff between those copies. After the unit each is stated once.

Terms.
- *Lift*: a loop's stored chart images placed end to end (`topo::pcurves::Lift`).
- *Curved lane*: `mesh::curved`, today's lane for iso-rectangle faces.
- *Chart lane*: `mesh::trimmed`. It has two emitters.
- *Lattice arm*: lattice plus constrained triangulation, corrected where a triangle's certificate reads over δ. On a cone it works in the cone's development (the cone unrolled flat).
- *Ruled walk*: `mesh::ruled_walk`, since PR 7096. It joins a cylinder or cone face's two rows (its rims, or a rim and the apex) in order of angle, with no lattice, no triangulation step and no development. Its module doc proves every triangle within δ.
- *Rows*: lattice lines of constant `v`.

### What was measured, and which copy is right

Every face the curved lane takes was meshed on both lanes at δ, 2δ and δ/2, over `mesh`'s suite and `sweep`'s meshing modules; the tour's budget set for the first run. Spindle faces that mesh are equal on every face. Every mesh both lanes made is closed, wound and within δ, with the same worst deviation on both.

| difference | cause | right copy |
|---|---|---|
| cone rectangles on the lattice arm: median 11.5 times, one 5.4 GB lattice | that arm lays rows its own doc says "move no bound" | a two-row face is walked, with no rows |
| 85 sphere pole faces, 3 columns against 4 | one guard (no vertex at two chart places with exactly one column between), two cures: add one, or double | the least count. Stepping by one equals the curved lane on every sphere face tried |
| 7 torus fillet quarter-bands, curved lane 1.5 times finer | its window, inverted from carrier points, spans a quarter turn plus 1.1e-14 to 5.6e-14; at a step of exactly π/4 that rounds up to 3 rows. The stored lift's span is exactly π/2: 1 row | the chart lane. The curved lane is not the standard |
| the thin lemon panics on the chart lane | its spindle face's boundary is one meridian seen at both ends of the chart, and its `v` span is under one step, so the lattice is empty and every triangle joins copies of one point and is dropped. The curved lane floors that strip at one row (`meridian_rows`) | the floor, stated in the table |

**Cone and cylinder rectangles on the ruled walk.** A cone is straight along its rulings, and `AnalyticRow::steps` says so for both lanes: no step along `v`. The chart lane already has the walk for that shape; today the route hands it only a rectangle whose straight side holds a point, and a bare rectangle is that face with no such point. Measured at δ, counting every repeat of a body:

| suite | chart | meshed on both | walk's triangle count equals the curved lane's |
|---|---|---|---|
| `mesh` | cylinder | 4,671 | 4,671 |
| `mesh` | cone | 1,105 | 1,105 |
| `sweep` | cylinder | 3,033 | 3,033 |
| `sweep` | cone | 210 | 210 |

- The same holds at 2δ and δ/2.
- No face refuses on the walk where the curved lane meshes it. The two short cone bands the lattice arm refused mesh on the walk.
- The walk declines one face, a one-seam cone that the curved lane refuses as well. None is declined for the kind of curve that carries an edge.
- The walk takes 0.29 to 0.46 of the curved lane's time.
- For comparison, the lattice arm with its cone rows switched off equals the curved lane on 597 of 643 distinct cone rectangles, keeps a fold-guard row on 44 full-turn frusta (up to 1.9 times) and refuses 2. So the walk is the right emitter for this shape, as unit 4c found on split-side faces.

**Faces the chart lane refuses.** Each body behind a refusal was run through the validity tiers and the finish. Every face that refuses because its outer loop winds the chart, or because its stored chart image is missing or stale, belongs to a body that is not valid at rest; the curved lane refuses 47 of the 48 winding-loop face rows too, under other names. The thin lemon is the one body found that is valid at rest, meshes on the curved lane and fails on the chart lane. One body was not run through the tiers: a torus meshed at δ at or above its tube radius, which folds on the chart lane only.

### The final state (A)

- **Route**: a plane, or the chart lane. `mesh` asks no rectangle door. `curved.rs`, `walk::loop_polygon`, `pole_columns`, `grid_counts`, the `Rectangle` token and the split-side route fact go. Every boundary reads its stored row.
- **Two emitters in the lane**: a cylinder or cone face whose lift is two rows is walked; every other face takes the lattice arm. The shape is read from the lift's image forms, not from carrier kinds.
- **The chart table states once**: the steps from each chart's cell bound; no rows on a cylinder; the cone's rows (next section); the pole guard with its least count; the strip's row floor.
- **One refusal site** for a loop that winds its chart: the lift's door. A face with no stored row refuses typed; the finish completes every row (DESIGN `[topology.tiers]`), so only an unfinished body reaches that.
- **Still possible afterwards**: a shape fact chooses the emitter; the cone's rows, below.
- **Consequences**:
  - every swept face's bytes move once (the D9 goldens, the tour's budget rows);
  - triangle counts fall on the torus bands and hold elsewhere;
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

- **B. Stop at unit 4.** Nothing moves. It keeps the second reader, which DESIGN `[one-way.places]` calls a defect by its own row ("A loop's position in its face's chart: its lift"), with the over-rounded rows it produces; two lattice statements that drift; and a lane that meshes a body whose stored rows contradict its chart. Its only merit is the cost of change.
- **C. A, plus a kept rectangle emitter as a fast path** for sphere and torus rectangles. Same counts; recovers the 1.1 to 1.5 times; brings back a rectangle test in the route. It can be added after A with a measurement in hand. I lean A.

### Text I would change

1. **`crates/mesh/README.md`** (yours, the S29 `[ev]` commits). The rule stands.
   - "Each lane (curved, trimmed, NURBS) chooses its grid step from the bound on a triangle inside one cell of its grid" becomes "Each chart's lattice step comes from the bound on a triangle inside one cell of that lattice".
   - The rim-chord bullet reads the face's stored row (`Pcurve::speed_bound`) for every face.
   - `MAX_CORRECTION_ROUNDS` drops "on the trimmed and the curved lane".
   - Under the mesher's other constants, add:
     > **quality, and a debt:** the lattice arm's rows on a cone face it does not walk (`AnalyticRow::lattice_rows`, graded by `trimmed::reach_graded` at `GAP_TURNS`). They are not sizing: a cone's cell bound reads no extent along a ruling, and the rows move no bound. They shape the triangulation so that the correction ends inside its budget. Measured without them: about four in ten such faces refuse typed with the budget spent, and of the rest those through or near the apex mesh at a small share of the triangles. They go when a cone face meshes without them.
   - The page then names no lane, which fits your answer on PR 7046 as the unit 4c file records it.
2. **The unit's stopping rule** ("if the chart lane cannot match the curved lane's density on rectangles, stop at unit 4"; agent-written, no words of yours found on it). It makes the curved lane the standard, which it is not on the torus. Replace it with:
   > Acceptance: no rectangle takes more triangles on the chart lane than on the curved lane today, and fewer only where the cause is named; no face of a body valid at rest that the curved lane meshes is refused. Where a face fails the first, the arm that breaks `[mesh.sizing]` is fixed for every face it takes; where one fails the second, the question is whether validity admits it.
3. **The unit's "every boundary point is on a lattice line"**: false as measured, and nothing needs it. Drop it.

### Yours, and not a question

- **Yours**: A, B or C; the README wording, including the cone rows' entry.
- **Not questions**: that a cone or cylinder rectangle is walked; 3 pole columns, not 4; the strip's row floor; faces with no stored image; faces whose loop winds.
- **Separate, not on this PR**: what a non-rectangular cone face lays; and the seamless cylinder or cone band, which DESIGN `[topology]` keeps valid ("a wall keeps the cuts its author wrote") and both lanes refuse today.

### Confidence

- the recommendation: likely
- ruled rectangles equal on the walk: sure (measured)
- the pole rule: sure (measured)
- the torus bands' cause and the lemon's cause: sure (measured)
- that the row floor cures the lemon: likely (the cause is measured, the cure is not built)
- every refused winding or unstored face outside validity: sure
- the cone rows as a debt: sure of the numbers, unsure of the cause

## For the orchestrator

Only what is new.

- **The marked sentence is gone**; the section states the walk's count as measured. I spot-read `walk-mesh.md`'s table against the sheet (cylinder 2,930 of 2,930, cone 643 of 643 at δ, no decline but "no rim run") and did not re-derive the per-repeat counts.
- **Worst deviation.** Your own read of 1.0000000008 δ on a cylinder is on both lanes and is inside the promise as the page words it (δ + ε, plus rounding). I left the figure out of `For Ev` as not a difference between the lanes. If Ev's text should carry it, one clause after "within δ" does it.
- **The one body still not run through the tiers**, the torus at δ at or above its tube radius, is the only item left that the acceptance line's second clause could catch. It is named in `For Ev`. Run the probe before the `[ev]` PR goes out, so that sentence can become "is valid, and is a robustness row" or "is not valid at rest".
- **The tour's run of the walk arm** is still building. Nothing in the section rests on it; the tour's first-run figures enter only through "the tour's budget rows move".
- **Pins for the PR body**: 28 fail with ruled rectangles walked, against 34 on the lattice arm, none newly. `quadric_pair_sections::a_loops_edges…` aborts on allocation in all three arms, so it is neither the cone rows' lattice nor a ruled rectangle's; it needs its own trace before the unit ships, as both reports said.
- **The lemon's issue file** can now state the cause as measured and the row floor as the expected cure. The floor has to be stated where the chart lane lays its lattice for a strip whose two sides are one meridian a period apart; the curved lane's `meridian_rows` reads that from its walk (`wrap_strip`), and the chart lane will have to read it from the trim polygon's repeated ids, as `repeat_columns` already does for the pole guard.
- **The debt entry's wording** changed by one clause from round 4 ("of the rest those through or near the apex mesh at a small share"), since the ordinary cone faces that mesh rowless take 1.13 times the triangles in total, not fewer.
