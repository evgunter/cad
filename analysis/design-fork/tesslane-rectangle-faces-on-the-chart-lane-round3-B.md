**What moved.** Three things, none of them the direction.
- **The cone clause comes out of the page text.** Non-rectangular cone faces with the rows off refuse at the correction budget's end on 98 of 249 cells at δ. That is the outcome I said in round 2 would hold the sentence "no step is laid along a ruling" out of `[mesh.sizing]`, and it does. "A ruled chart lays no rows on any face" is not this unit's final state.
- **The walk stays.** The rowless lattice arm does not meet the bar I set for retiring it: two short cone bands still refuse `DevelopedMerge`, and 44 full-turn frusta keep a fold-guard row at up to 1.9 times.
- **The thin lemon is the one valid body the move would break.** It is now a condition of the unit, not a side issue.

The pole count and the at-rest probes confirmed what both reports expected.

## For Ev

**Recommendation (likely): do unit 6.** One lane meshes every non-planar face, reading the face's place in its chart from the stored lift. `curved.rs` and its chart-inverse walk retire. The measurements do not test "a rectangle is a case of the chart lane". They show two things written twice:

- **the lattice a chart lays**: `curved::grid_counts`, and again `chart_table::AnalyticRow::lattice_rows` with `trimmed::repeat_columns`;
- **a loop's place in its chart**: the stored lift, and again `walk::loop_polygon`, which inverts the chart at carrier points.

Every triangle difference measured is a line of the diff between those copies. After the unit each is stated once.

Terms.
- *Lift*: a loop's stored chart images placed end to end (`topo::pcurves::Lift`).
- *Curved lane*: `mesh::curved`, today's lane for iso-rectangle faces.
- *Chart lane*: `mesh::trimmed`. It has two emitters.
- *Lattice arm*: lattice plus constrained triangulation; on a cone it works in the cone's development (the cone unrolled flat).
- *Ruled walk*: `mesh::ruled_walk`, since PR 7096. It joins a cylinder or cone face's two rows (its rims, or a rim and the apex) in order of angle, with no lattice, no triangulation step and no development. Its module doc proves every triangle within δ.

### What was measured, and which copy is right

Every face the curved lane takes was meshed on both lanes at δ, 2δ and δ/2, over `mesh`'s suite, `sweep`'s meshing modules and the tour's budget set. Cylinder and spindle faces come out equal on every face. Every mesh both lanes made is closed, wound and within δ. The differences:

| difference | cause | right copy |
|---|---|---|
| cone rectangles, median 11.5 times, one 5.4 GB lattice | the first run sent them to the lattice arm, which lays rows its own doc says "move no bound" | a two-row face is walked, with no rows |
| 85 sphere pole faces, 3 columns against 4 | one guard (no vertex at two chart places with exactly one column between), two cures: add one, or double | the least count that clears the guard. Measured: stepping by one equals the curved lane on every sphere face tried |
| 7 torus fillet quarter-bands, curved lane 1.5 times finer | its window is inverted from carrier points, lands an ulp over a quarter turn and tips a ceiling; the lift has the span exactly (likely, not traced) | the chart lane. The curved lane is not the standard |
| the thin lemon panics on the chart lane | its spindle face is a strip whose three boundary points share one meridian; the curved lane floors such a strip at one row, the chart table has no floor (likely, not measured) | the floor, stated in the table |

**The cone, in full.** A cone is straight along its rulings, and `AnalyticRow::steps` says so for both lanes: no step along `v`. The curved lane lays one strip between the rims. The chart lane already has the ruled walk for exactly that shape; today the route hands it only a rectangle whose straight side holds a point, and a bare rectangle is that face with no such point.
- **[Rests on the walk's count, which is not yet measured.]** On the walk a cone rectangle has the curved lane's boundary points and no interior point, so the same number of triangles, and no pass through the development.
- Measured instead: the lattice arm with its cone rows switched off gives the curved lane's count on every cone rectangle except 44 full-turn frusta, where a fold-guard row stays (up to 1.9 times), and two short bands it still refuses because the development merges their points. So the rowless lattice arm is close and the walk is the better emitter for this shape. Unit 4c reached the same choice on split-side faces.

**Faces the chart lane refuses.** Each body behind a refusal was run through the validity tiers and the finish.
- Every face that refuses because its outer loop winds the chart, or stores no chart image, belongs to a body that is not valid at rest: hand-placed test bodies, a strutted cap, a face re-charted under its old rows. The curved lane refuses 47 of the 48 winding-loop face rows too, under other names.
- The thin lemon is the one body found that is valid at rest, meshes on the curved lane and fails on the chart lane. The unit fixes it before it lands.

### The final state (A)

- **Route**: a plane, or the chart lane. `mesh` asks no rectangle door. `curved.rs`, `walk::loop_polygon`, `pole_columns`, `grid_counts`, the `Rectangle` token and the split-side route fact go. Every boundary reads its stored row.
- **Two emitters in the lane**: a ruled face whose lift is two rows is walked; every other face takes the lattice arm. The shape is read from the lift's image forms, not from carrier kinds.
- **The chart table states once**: the lattice steps, the pole guard with its least count, the strip's row floor.
- **One refusal site** for a loop that winds its chart: the lift's door. A face with no stored row refuses typed; the finish completes every row (DESIGN `[topology.tiers]`), so only an unfinished body reaches that.
- **Still possible afterwards**: a shape fact chooses the emitter; and the lattice arm's cone rows on non-rectangular cone faces, with their missing cap on columns times rows. That last one is a real defect, measured both ways. With the rows off, 98 of 249 such cells refuse when the correction's six rounds run out. Where they do mesh, faces through the apex take 4% of the triangles the rows give. So today's rows are far too many and no rows is too few. That needs its own design pass and is not this unit.
- **Consequences**: every swept face's bytes move once (the D9 goldens, the tour's budget rows). Counts fall on the torus bands and hold elsewhere. Sphere, torus and spindle rectangles take 1.1 to 1.5 times the wall time. Reversible: nothing a body stores changes.

**B. Stop at unit 4.** Nothing moves. It keeps the second reader, which DESIGN `[one-way.places]` calls a defect by its own row ("A loop's position in its face's chart: its lift"), with the ulp-tipped rows it produces; two lattice statements that drift; and a lane that meshes a body whose stored rows contradict its chart. Its only merit is the cost of change.

**C. A, plus a kept rectangle emitter as a fast path.** Same counts; recovers the 1.1 to 1.5 times on sphere and torus rectangles; brings back a rectangle test in the route. It can be added after A with a measurement in hand, so A is the easier to reverse. I lean A.

### Text I would change

1. **`crates/mesh/README.md` `[mesh.sizing]`** (yours, the S29 `[ev]` commits). The rule stands. Three passages:
   - "Each lane (curved, trimmed, NURBS) chooses its grid step from the bound on a triangle inside one cell of its grid" becomes "Each chart's lattice step comes from the bound on a triangle inside one cell of that lattice". The page's own bullets already say "each chart has a cell bound".
   - The rim-chord bullet reads the face's stored row (`Pcurve::speed_bound`) for every face, with no "on the curved lane an iso circle".
   - `MAX_CORRECTION_ROUNDS` drops "on the trimmed and the curved lane".
   - **Not added**: a sentence that no step is laid along a ruling. It is true of a two-row face and false of working code on other cone faces until the design pass above. The page then names no lane and no emitter, which fits your answer on PR 7046 as the unit 4c file records it.
2. **The unit's stopping rule** ("if the chart lane cannot match the curved lane's density on rectangles, stop at unit 4"; agent-written, no words of yours found on it). It makes the curved lane the standard, and the curved lane is the finer one on the torus bands. Replace it with:
   > Acceptance: no rectangle takes more triangles on the chart lane than on the curved lane today, and fewer only where the cause is named; no face of a body valid at rest that the curved lane meshes is refused. Where a face fails the first, the arm that breaks `[mesh.sizing]` is fixed for every face it takes; where one fails the second, the question is whether validity admits it.
3. **The unit's "every boundary point is on a lattice line"** is false as measured and nothing needs it. Drop it.

### Yours, and not a question

- **Yours**: A, B or C, and the `[mesh.sizing]` wording.
- **Not questions**: that a cone rectangle is walked; 3 pole columns, not 4; the strip's row floor; the unminted test bodies; faces whose loop winds (none is valid at rest).
- **Separate, later**: what a non-rectangular cone face lays.

### Confidence

- the recommendation: likely
- the walk's count equals the curved lane's: likely until measured, then sure
- the pole rule: sure
- every refused winding or unstored face is outside validity: sure
- the lemon's cause and the torus bands' cause: likely
- non-rectangular cones needing a design pass: sure of the numbers, unsure of the answer

## For the orchestrator

**The marked sentence** is the first bullet under "The cone, in full". When the walk's run lands:
- if `walkable` admits every cone and cylinder rectangle, counts equal and nothing refuses, drop the marker and add the count;
- if it declines some by carrier kind, that is the planned change to read the lift's forms;
- if it declines by shape, name the class and say those faces take the lattice arm with rows;
- if a walked bare rectangle refuses or reads over δ, come back to me: the walk's proof says it cannot, so that would be a defect to fix before the move.

**Conditions of the unit that the acceptance line implies.**
- The thin lemon meshes on the chart lane. The cause is still inferred (`curved::meridian_rows` against no floor in `lattice_rows`); measure it first.
- `split_rulings::a_cone_band_shorter_than_the_developments_resolution_meshes` meshes. It should, on the walk.
- The two bodies not run through the tiers (the torus at δ at or above its tube radius; the short cone band) are settled the same way: run the probe.

**Not traced, and worth a line each before the PR.**
- The 50 cells with the curved lane's `nu` 9 against 8. The first run shows the pattern on a full turn at the capped step of exactly π/4, so it is probably the same ulp-over-the-span tip as the torus bands. It is harmless on a ruled face, which lays no interior point.
- `quadric_pair_sections::a_loops_edges…` still aborts on allocation with the cone rows off, so its lattice is not the cone rows'. The columns-times-rows cap issue should say so.
- The torus quarter-band's two spans.

**The cone-rows issue** (`a-cone-and-a-spline-cylinder-keep-the-rows-a-cylinder-face-no-longer-lays`) now has its owed measurement. Append the numbers and re-band it up from P3: after unit 6 it is the one place the lattice arm does not meet the page's rule as written.
- For its designer: every refusal is the budget's end with 98 or more points added, so the correction's point rule is as much in question as the rows. Unit 4c noted the same of its one refinement rule.
- `reach_graded`'s rows were not switched off.
- `lattice_rows`' doc sentence that a rowless face near its apex "holds triangles truly past δ" is stale: with the correction on, such a face meshes within δ or refuses typed.

**Pins.** Expect the unit to move the D9 goldens and the tour rows, and to drop the cone-strip pins, the 5.4 GB abort and the curved-lane-subject rows. The nine `reach_probes` rows that fail with rows off are not this unit's, since it leaves the rows on.

**Build details, unchanged from earlier rounds.**
- `walkable` reads the lift's image forms.
- `Lane` is planar or chart, and the memo key folds the emitter inside the lane.
- Count columns inside a span by arithmetic when `repeat_columns` steps by one.
- The docs in `chart_table` that name per-lane readers go with the duplication.

**Provenance, unread.** I read no PR thread. Ev's PR 7046 answer is as the unit 4c file quotes it. `[one-way.places]`' lift row is commit `ccd4828d6d4` (2026-11-12); whether Ev asked for it is unchecked. The seamless band stays off this question: DESIGN's seam clause (`[ev]` commit `bfe06c69205`) keeps it valid, both lanes refuse it today, and it is a reach row.

**The other designer.** As of round 2 we recommended the same final state. The only thing I have changed since is holding the ruled-axis sentence out of the page, on this data. If the other report keeps that sentence, that is the one difference to reconcile.
