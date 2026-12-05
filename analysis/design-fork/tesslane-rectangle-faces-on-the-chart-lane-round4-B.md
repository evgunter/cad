**1. What moved, and the split.** I now agree with the other report: the cone's rows on faces that are not rectangles get an entry in the README's list of other constants, as *quality, and a debt*. My argument was against ratifying a sentence that is false of working code ("no step along a ruling"). The other report answers it from the other side: once the rule's subject becomes "each chart's lattice step comes from the bound on a triangle inside one cell", rows that come from no cell bound and are listed nowhere make the page false by omission. The page already carries one debt in the present tense (`BOUNDARY_CLEARANCE`), so this is its own form and not status scaffolding. There is no split left for Ev to rule on. I add two things to the entry: it names `trimmed::GAP_TURNS`, a hand-chosen constant of the same mechanism that the list does not carry today; and it states what breaks without the rows, in one clause.

**2. The other report's claims that mine does not make.**
- *"Equal on 471 of 643 faces"* understates. 471 is the two groups where every face is equal. By the sheet's own counts, of the other 172 a further 126 are equal, 44 carry the fold-guard row and 2 refuse: 597 of 643 equal. Looked at: `cones-mesh.md`, rows-off table, the "faces with reach-graded rows" column (32 and 12).
- *"The cylinder's own measurement showed that plane losing to a column-strip metric"*: right. `AnalyticRow::trimmed_metric`'s doc: under the cylinder's development 180 of 900 cells refuse `CertificateExceeded` "with the correction's budget spent", the same signature as the rowless cone refusals. One caution for whoever carries it to cones: `AnalyticRow::development`'s doc says why a cone is triangulated unrolled (in the chart, the apex's copies and two points of a ruling can make a zero-area triangle), so a strip metric on a cone needs its own answer at the apex.
- *Provenance of the seam clause*: `bfe06c69205` is right. `git show bfe06c69205 -- docs/DESIGN.md` adds the line "A wall keeps the cuts its author wrote and the kernel ...". The other report's `73d30b0ea87` is the newest hit of `-S`, not the oldest.
- Nothing else found wrong.

**3. My `For Ev` changes** (the cone entry, and the corrected cone figures), so here it is whole.

## For Ev

**Recommendation (likely): do unit 6.** One lane meshes every non-planar face, reading the face's place in its chart from the stored lift. `curved.rs` and its chart-inverse walk retire. Two conditions come first: the thin lemon meshes on the chart lane, and a cone or cylinder rectangle goes to the chart lane's ruled walk.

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

Every face the curved lane takes was meshed on both lanes at δ, 2δ and δ/2, over `mesh`'s suite, `sweep`'s meshing modules and the tour's budget set. Cylinder and spindle faces are equal on every face. Every mesh both lanes made is closed, wound and within δ.

| difference | cause | right copy |
|---|---|---|
| cone rectangles, median 11.5 times, one 5.4 GB lattice | the first run sent them to the lattice arm, which lays rows its own doc says "move no bound" | a two-row face is walked, with no rows |
| 85 sphere pole faces, 3 columns against 4 | one guard (no vertex at two chart places with exactly one column between), two cures: add one, or double | the least count. Measured: stepping by one equals the curved lane on every sphere face tried (sure) |
| 7 torus fillet quarter-bands, curved lane 1.5 times finer | its window is inverted from carrier points, lands an ulp over a quarter turn and tips a ceiling (likely, not traced) | the chart lane. The curved lane is not the standard |
| the thin lemon panics on the chart lane | its spindle face is a strip whose boundary points share one meridian; the curved lane floors such a strip at one row, the chart table has no floor (likely, not measured) | the floor, stated in the table |

**The cone rectangle.** A cone is straight along its rulings, and `AnalyticRow::steps` says so for both lanes: no step along `v`. The curved lane lays one strip between the rims. The chart lane already has the ruled walk for that shape; today the route hands it only a rectangle whose straight side holds a point, and a bare rectangle is that face with no such point.
- **[Rests on the walk's count, which is not yet measured.]** On the walk a cone rectangle has the curved lane's boundary points and no interior point, so the same number of triangles, and no pass through the development.
- Measured instead: the lattice arm with its cone rows switched off equals the curved lane on 597 of 643 cone rectangles in the mesh suite and on all 195 in `sweep`, with no correction point. Of the rest, 44 full-turn frusta keep one fold-guard row (up to 1.9 times) and 2 short bands refuse because the development merges their points. The walk does neither, so it is the better emitter for this shape. Unit 4c reached the same choice on split-side faces.

**Faces the chart lane refuses.** Each body behind a refusal was run through the validity tiers and the finish. Every face that refuses because its outer loop winds the chart, or stores no chart image, belongs to a body that is not valid at rest; the curved lane refuses 47 of the 48 winding-loop face rows too, under other names. The thin lemon is the one body found that is valid at rest, meshes on the curved lane and fails on the chart lane.

### The final state (A)

- **Route**: a plane, or the chart lane. `mesh` asks no rectangle door. `curved.rs`, `walk::loop_polygon`, `pole_columns`, `grid_counts`, the `Rectangle` token and the split-side route fact go. Every boundary reads its stored row.
- **Two emitters in the lane**: a cylinder or cone face whose lift is two rows is walked; every other face takes the lattice arm. The shape is read from the lift's image forms, not from carrier kinds.
- **The chart table states once**: the steps from each chart's cell bound; no rows on a cylinder; the cone's rows (next section); the pole guard with its least count; the strip's row floor.
- **One refusal site** for a loop that winds its chart: the lift's door. A face with no stored row refuses typed; the finish completes every row (DESIGN `[topology.tiers]`), so only an unfinished body reaches that.
- **Still possible afterwards**: a shape fact chooses the emitter; the cone's rows, below.
- **Consequences**: every swept face's bytes move once (the D9 goldens, the tour's budget rows). Counts fall on the torus bands and hold elsewhere. Sphere, torus and spindle rectangles take 1.1 to 1.5 times the wall time. Reversible: nothing a body stores changes.

### The cone's rows on faces that are not rectangles

Not this unit's to fix, but the page must say what they are.
- They are not sizing. Along a ruling the cone's bound needs no step.
- They cannot simply go. With them off and the correction on, 98 of 249 such cells at δ refuse typed, each with the correction's six rounds spent. No face meshed past δ either way.
- They are far too many. Where the rowless face does mesh, faces through the apex take 4% of the triangles the rows give.
- A likely cause, not measured for cones: the lattice arm triangulates a cone unrolled flat, and the cylinder's own measurement showed that plane losing to a column-strip plane with the same refusals.
- So they belong on the page as *quality, and a debt*, beside `BOUNDARY_CLEARANCE`, until a design pass of their own says what such a face lays.

### The other answers

- **B. Stop at unit 4.** Nothing moves. It keeps the second reader, which DESIGN `[one-way.places]` calls a defect by its own row ("A loop's position in its face's chart: its lift"), with the ulp-tipped rows it produces; two lattice statements that drift; and a lane that meshes a body whose stored rows contradict its chart. Its only merit is the cost of change.
- **C. A, plus a kept rectangle emitter as a fast path.** Same counts; recovers the 1.1 to 1.5 times on sphere and torus rectangles; brings back a rectangle test in the route. It can be added after A with a measurement in hand. I lean A.

### Text I would change

1. **`crates/mesh/README.md`** (yours, the S29 `[ev]` commits). The rule stands.
   - "Each lane (curved, trimmed, NURBS) chooses its grid step from the bound on a triangle inside one cell of its grid" becomes "Each chart's lattice step comes from the bound on a triangle inside one cell of that lattice".
   - The rim-chord bullet reads the face's stored row (`Pcurve::speed_bound`) for every face.
   - `MAX_CORRECTION_ROUNDS` drops "on the trimmed and the curved lane".
   - Under the mesher's other constants, add:
     > **quality, and a debt:** the lattice arm's rows on a cone face it does not walk (`AnalyticRow::lattice_rows`, graded by `trimmed::reach_graded` at `GAP_TURNS`). They are not sizing: a cone's cell bound reads no extent along a ruling, and the rows move no bound. They shape the triangulation so that the correction ends inside its budget. Measured without them: about four in ten such faces refuse typed with the budget spent, and the rest mesh at a small share of the triangles. They go when a cone face meshes without them.
   - The page then names no lane, which fits your answer on PR 7046 as the unit 4c file records it.
2. **The unit's stopping rule** ("if the chart lane cannot match the curved lane's density on rectangles, stop at unit 4"; agent-written, no words of yours found on it). It makes the curved lane the standard, which it is not on the torus. Replace it with:
   > Acceptance: no rectangle takes more triangles on the chart lane than on the curved lane today, and fewer only where the cause is named; no face of a body valid at rest that the curved lane meshes is refused. Where a face fails the first, the arm that breaks `[mesh.sizing]` is fixed for every face it takes; where one fails the second, the question is whether validity admits it.
3. **The unit's "every boundary point is on a lattice line"**: false as measured, and nothing needs it. Drop it.

### Yours, and not a question

- **Yours**: A, B or C; the README wording, including the cone rows' entry.
- **Not questions**: that a cone rectangle is walked; 3 pole columns, not 4; the strip's row floor; faces with no stored image; faces whose loop winds.
- **Separate, not on this PR**: what a non-rectangular cone face lays; and the seamless cylinder or cone band, which DESIGN `[topology]` keeps valid ("a wall keeps the cuts its author wrote") and both lanes refuse today.

**Confidence.** Recommendation: likely. Pole rule: sure. Cone rectangles equal on the walk: likely until measured. Every refused winding or unstored face outside validity: sure. Lemon and torus causes: likely. The cone rows as a debt: sure of the numbers, unsure of the cause.

## For the orchestrator

- **The two reports now agree on the code and on the text.** Differences left are wording only: the other report's stopping-rule replacement is three bullets, mine is one block; either serves. Its "471 of 643" should read 597 if you take its section.
- **The marked sentence** is the first bullet under "The cone rectangle". Outcomes, as before: every face equal, drop the marker and add the count; declined by carrier kind, the planned `walkable` change; declined by shape, name the class; a walked bare rectangle that refuses or reads over δ contradicts the walk's proof, so come back to me.
- **Preconditions of the build**, shared with the other report: the lemon's cause measured and fixed; `quadric_pair_sections::a_loops_edges…`' allocation abort traced (it is not the cone rows); the torus at δ at or above its tube radius and the short cone band run through the at-rest probe.
- **The debt entry's figures** ("about four in ten", "a small share") are from `cones-mesh.md` at δ: 98 of 249 refuse; totals 0.04 to 0.06 through and near the apex, 1.13 elsewhere. "A small share" is true only of the apex groups, so if a reviewer wants it exact, write "at 4% to 113% of the triangles, least through the apex". Keep the table in the PR body and the issue, as `MAX_CORRECTION_ROUNDS`' entry does.
- **`GAP_TURNS`** is hand-chosen by a measurement in its own doc and is in no list on the page today; the entry is where it gets one. Check its doc says which kind it is, as the page requires of each constant.
- **Cone-rows issue**: append the rows-off table, the budget-end signature, the `trimmed_metric` pointer and the apex caution from point 2 above; re-band it up from P3.
- **Unread provenance**, unchanged: no PR thread read; `[one-way.places]`' lift row is commit `ccd4828d6d4`.
