## For Ev

**Recommendation (likely): do unit 6, but not as the unit states it.** One lane meshes every non-planar face from the face's stored lift. What the measurement found is not a verdict on "a rectangle is a case of the chart lane". It found two things written down twice:

- **the lattice a chart lays** is stated in `curved::grid_counts` and again in `chart_table::AnalyticRow::lattice_rows` with `trimmed::repeat_columns`;
- **a loop's place in its chart** is read from the stored lift and again by `walk::loop_polygon`, which inverts the chart at carrier points.

Every triangle-count difference in the measurement is a line of the diff between those copies. The final state has one copy of each; `[mesh.sizing]` then names no lane, and the unit's stopping rule is replaced.

Terms. *Lift*: a loop's stored chart images placed end to end (`topo::pcurves::Lift`). *Curved lane*: `mesh::curved`, today's iso-rectangle lane. *Chart lane*: `mesh::trimmed`. *Lattice arm*: the chart lane's lattice plus constrained triangulation. *Ruled walk*: `mesh::ruled_walk`, the chart lane's second emitter, which joins a cylinder or cone face's two rows in order of angle with no lattice and no triangulation step (PR 7096). *Row*: a rim, or the apex as one point. *Ruled chart*: cylinder or cone, straight along `v`.

### Premise corrections (checked against the measurement's own data files)

1. **The cone column measures an arm no ruled rectangle should take** (sure of the routing, likely of the consequence). The measurement switch sends a bare-sided cone rectangle to the lattice arm (`Trim::Structural`). The chart lane already has the ruled walk for a cone or cylinder face whose loop is two rows; the route hands it only rectangles with a split side, and a bare rectangle is that face with zero side points. On the walk the count equals the curved lane's by construction: the boundary points are identical (measured), there is no interior point, so both are n − 2 triangles. The median 11.5 times, the 6,151 times, the 5.4 GB lattice, the `DevelopedMerge` refusal and the 2.5 to 6 times wall time all belong to the lattice arm's rows. Not run: that `trimmed::walkable` admits all 1,735 faces.
2. **No face inside `tessellate`'s contract is lost to a loop that does not close** (sure). Of the 48 `OuterOpen` face rows in the mesh suite, the curved lane refuses 47 as well (`MeridianFreeCurvedFace`, `SingleColumnCurvedFace`: rim-only caps, the one-rim cylinder face, the rim-free torus loop). The other is the strutted cap, which tier 2 refuses and whose own test calls no promise. The valid seamed cap meshes on both lanes at 105 triangles each. The curved lane does not "close it through the pole or the period"; the two lanes refuse the same faces under different names.
3. **Every face with no usable stored image is outside the finish** (likely). The finish completes a body's rows and refuses a stale one (`topo::mint_pcurves`' doc). The `LiftGap` and `TrimLoopOrientation` faces are hand-built witnesses that never passed it, and `patch_memo`'s face re-charted in place under its old rows.
4. **"Cylinder: all exactly 1" is arithmetic, not agreement**: with no rows any triangulation of the same boundary has the same count. The triangles differ; the count cannot.

### Each difference, traced to which copy is right

| difference | cause | which is right |
|---|---|---|
| cone, 1,639 faces | `AnalyticRow::steps` says no step along a ruling, for both lanes. The curved lane obeys it (one strip, with a theorem). The lattice arm overrides it with rows that, by `lattice_steps`' own doc, "shape the triangulation and move no bound": a stand-in from before the lane had a correction. The cylinder's went in PR 7526. | no rows; the walk |
| sphere, 85 pole faces | one condition (no vertex held at two chart places with exactly one lattice column between them), two cures: `pole_columns` adds one column (2 to 3), `repeat_columns` doubles (2 to 4) | the condition as `repeat_columns` states it, which is general; cured by the least count that meets it, which is 3 here |
| torus, 7 fillet quarter-bands at 0.67 | the curved lane lays 3 rows over a quarter turn at a π/4 step: its window comes from inverted carrier points and lands an ulp over π/2, so the ceiling tips. The lift stores the span exactly and gives 2 (likely; read from the counts) | the chart lane; the curved lane is 1.5 times too fine on main today |
| thin lemon panic | the face is a strip with all 3 boundary points on one meridian. The curved lane floors its rows at one (`meridian_rows`), because without a row no triangle has three distinct corners. The chart table has no such floor, so the face emits nothing and the census counts zero (likely) | the floor, stated in the table |
| one torus at 6.2 times | δ above the tube radius, where the page already says a mesh within δ may enclose nothing | not a density finding (unsure of the fold mechanism) |

### The answers, as final states

**A. One lane, one copy of each (recommended).**
- A face is routed on its surface kind only: plane, or chart lane. `mesh` asks no rectangle door; `curved.rs`, `walk::loop_polygon`, `wrap_strip`, `band_columns`, the `Rectangle` token and the split-side route fact go. The walk already defers to the lift in its two hardest cases (pole-to-pole bands and the wrap strip), so it is a second reader that trusts the first where it matters.
- The chart table states the lattice once: no rows on a ruled chart whose face is two rows (walked), the pole-column condition with its least cure, the strip's row floor.
- A loop that winds its chart refuses in one place, the lift's door (`OuterOpen`), which carries how far it winds. That face holds a pole or wraps a period: the interior-pole form you tabled, and nothing here reopens it. The two curved-lane refusals retire into it.
- A face with no stored row refuses typed (`DomainUnread { Gap }`); the witnesses are built through the finish.
- Leaves possible: two emitters inside the lane (walk and lattice arm), chosen by a shape fact; the lattice arm's cone rows and their missing columns-times-rows cap on non-rectangular cone faces (both open issues, unchanged by this).
- Consequences: every swept face's bytes move once; triangle counts move on 85 sphere faces only if doubling is kept, and fall on the 7 torus bands; sphere, torus and spindle rectangles take 1.1 to 1.5 times the wall time, cylinders 0.8 to 1.2. Reversible: nothing a body stores changes.

**B. Stop at unit 4.** Nothing moves. It keeps the second reader, which DESIGN `[one-way.places]` calls a defect by its own row ("A loop's position in its face's chart: its lift"; written 2026-11-12, I did not read its PR), with the dust it produces (the 6.8e-49 column in the unit file, the ulp-over-π/2 row above), two lattice statements that will keep drifting, and a lane that meshes a body whose stored rows contradict its chart. Its merit is cost of change, which does not rank.

**C. A, plus a kept rectangle emitter as a fast path** (uniform grid on a convex box, no inside-outside pass), reading the same lift and the same table. Same counts as A; recovers the 1.1 to 1.5 times on sphere and torus rectangles. Leaves a third emitter and a rectangle test in the route, which is the routing-by-boundary the plan removed. Defensible only if run time on swept faces matters; `[mesh.sizing]` says the work meant is centrally the code's. It can be added after A with a measurement in hand, so A is also the easier to reverse.

I lean A over C, and B is not close (likely).

### Ratified and planned text I would change

1. **`crates/mesh/README.md` `[mesh.sizing]`** (yours: the S29 `[ev]` PR, rewritten on your review). The rule's sentence is the only place sizing is per lane; its own bullets already say "each chart has a cell bound".
   - "Each lane (curved, trimmed, NURBS) chooses its grid step from the bound on a triangle inside one cell of its grid" becomes "Each chart's lattice step comes from the bound on a triangle inside one cell of that lattice, the coarsest step the bound allows at δ; along an axis the bound does not read (a ruling) no step is laid." The cone rows contradict the page as it reads today; this says so in the open.
   - The rim-chord bullet's "the image is the one the face's lane reads: on the curved lane an iso circle ...; on the trimmed lane's ... arms the stored row" becomes "the image is the face's stored row, whose speed is `Pcurve::speed_bound`".
   - `MAX_CORRECTION_ROUNDS`' "on the trimmed and the curved lane" drops.
   - The page then names no lane and no emitter, which is your answer on PR 7046 as the unit 4c file records it: the page says what a mesh must be, not how its triangles are made.
2. **The unit's stopping rule** ("if the chart lane cannot match the curved lane's density on rectangles, stop at unit 4") asks the wrong question twice. Density belongs to the chart's lattice statement, not to a lane, and where the two copies differ the page already picks. And the curved lane is not the standard: it is the finer one on the torus bands. Replace it with an acceptance line: no rectangle takes more triangles than on the curved lane today, and fewer only where the cause is named.
3. **The unit's "what it is"**: "the chart lane's case in which every boundary point is on a lattice line" is false as measured (1,112 cone faces and the torus bands have rim points off the columns) and nothing needs it. A rectangle is a face like any other: domain from the lift, lattice from the chart's row. Only the ruled walk needs a shape, and it needs two rows.

### Yours, and not a question

- **Yours**: A, B or C; and the `[mesh.sizing]` wording.
- **Not questions** (the page or an existing mechanism already answers): no rows on a cone rectangle; 3 rather than 4 pole columns; the strip's row floor; the unminted witnesses; faces whose loop winds (both lanes refuse today); the lattice's allocation cap.

## For the orchestrator

**Errors in the brief.**
- "8 whose outer loop does not close ... the curved lane closes it through the pole or the period" is contradicted by `data/mesh-suite.jsonl.gz`: filter face rows on `chart_refusal` and read `off.ok`. Across the three δ: `OuterOpen` 47 with the curved lane refusing and 1 meshing (the strutted cap, coarse δ); `Gap` 24 and 6; `SelfTouchingTrimLoop` 3 and 0. `mesh-suite.md` section 3's heading ("where the curved lane meshed") covers faces the curved lane refuses too; `analyse.py` should split on `off.ok`.
- Faces the curved lane meshes and the chart lane does not, mesh suite at base δ: 2 `DevelopedMerge` (lattice arm, gone on the walk), 2 `LiftGap` and 2 `TrimLoopOrientation` (all `patch_memo::the_curved_lane_misses_...`, a face re-charted in place), 1 `FoldedTriangle` (torus, δ = 3). Plus the lemons in `sweep`.
- "A rectangle is meshed on the chart lane" hides that the chart lane has two emitters, and the switch (`route_of`, the `measure::rectangle_to_chart_lane` branch) picks `Trim::Structural` for ruled rectangles.

**Owed before the `[ev]` PR, cheap.** Re-run the cone and cylinder halves with the switch sending a ruled rectangle to `Trim::Walked` where `trimmed::walkable` says yes: triangles, refusals, time, and how many of the 1,735 it declines. My cone claim rests on reading `ruled_walk`'s module doc, `walkable` and the n − 2 count, not on a run. Also re-check the 34 pins: the cone-strip pins, both allocation aborts and `DevelopedMerge` should fall away.

**Claims I could not check.** The torus quarter-band cause (inferred from nv = 3 against 2 gaps at span π/2, step exactly π/4; not traced into `walk`). The lemon cause (inferred from `bverts` 3, curved nv = 2 and `meridian_rows`' doc). Whether a least-count search for the pole condition is as simple as doubling for many spans: it terminates at the same bound (spacing under half the shortest span), but `repeat_columns`' doc gives monotone column sets as the reason for doubling, so read that before changing it. If it is not simple, keeping doubling costs 85 small faces one column each and is defensible under "without extra work".

**Assumed.** Ev's PR 7046 answer as quoted in the unit 4c file; I read no PR thread. The provenance of `[one-way.places]`' lift row is a docs commit of 2026-11-12 (`ccd4828d6d4`); whether Ev asked for it is unread. `[mesh.sizing]`'s rule text is from the S29 `[ev]` commits of 2026-10-25.

**Detail for the build, not for Ev.**
- `trimmed::walkable` reads carrier kinds (`Curve3::Line` or `Circle`). In the final state it should read the lift's image forms (two `v`-constant rows joined by `u`-constant sides), so the route reads one thing and the plan's "never routed by what kind of curve bounds it" holds.
- `Lane` becomes planar or chart; the emitter is the chart lane's own choice, and the memo key folds it there.
- `chart_table`'s module doc and `lattice_steps`' doc name per-lane readers ("which this lane reads alone", "the curved lane's is ..."). Those sentences are the map of the duplication and go with it.
- With cone rows off every two-row face, the only chart ever measured dirty for issue 678's fan (the cone, per `pole_columns`' doc) reaches the pole condition only on non-rectangular lattice-arm faces. Whether the sphere and spindle need the floor at all is a separate question Ev answered once (2026-08-19, per that doc); I did not reopen it.

**Defects off the question, to file or append.**
- The curved lane lays 3 rows where 2 serve on a torus fillet quarter-band, on main today (1.5 times the triangles; 7 faces in the mesh suite at base δ, 18 at 2δ). It closes with unit 6; worth a row if unit 6 waits.
- `a-thin-lemon-rectangle-on-the-chart-lane-leaves-a-chord-segment-uncovered` says the cause is not measured: append the `meridian_rows` reading above for whoever confirms it.
- `a-cone-and-a-spline-cylinder-keep-the-rows...`: its owed measurement (cone rows off with the correction on) is now unblocked by PR 7615 and is what decides the lattice arm's cone rows on non-rectangular faces. It is independent of unit 6 once ruled rectangles are walked.
- `the-chart-lanes-cone-lattice-has-no-cap-on-columns-times-rows` stands as filed; on main it is reachable by a needle cone face that is not a rectangle.
