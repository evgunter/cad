## For Ev

**Recommendation (likely): do unit 6 and retire `curved.rs` and its walk.** Every non-planar face is meshed by the chart lane from its stored lift. Today two pieces of code each state two things:
- **What lattice a chart lays**: `curved::grid_counts`, and again `chart_table::AnalyticRow::lattice_rows` with `trimmed::repeat_columns`.
- **Where a loop sits in its chart**: the stored lift, and again `walk::loop_polygon`, which inverts the chart at carrier points.

After the unit each is stated once. Where the two copies differ, the chart's lattice statement decides, not the curved lane.

**What the measurement shows**, per difference:
- **Cone (the 29×, the 5.4 GB lattice, `DevelopedMerge`, the 2.5–6× time).** The measurement switch sent bare cone rectangles to the chart lane's lattice arm (`Trim::Structural`). The chart lane already has a second emitter for exactly this shape: the ruled walk (`mesh::ruled_walk`). It joins a cylinder or cone face's two rows (its rims, or a rim and the apex) in order of angle. It needs no lattice and no correction, and its module doc proves every triangle is within δ. Today the route gives it only rectangles with a split side, and a bare rectangle is that face with no side points. On the walk a cone rectangle has the curved lane's boundary points and no interior point, so the same count. So a cone face lays no rows, and the two lanes disagree only because the switch chose the wrong emitter. (sure that the routing is what the switch did; likely about the counts, not yet run.)
- **Sphere pole faces (85).** Both lanes guard the same condition: no vertex held at two chart places with exactly one lattice column between them (issue #678's fan). The rule is that condition, met by the least column count, which is 3 here. `pole_columns` happens to compute that count; `repeat_columns` doubles to 4, more than the guard needs. (likely)
- **Torus quarter-bands (7, at 0.67).** Here the curved lane is the finer one: it lays 3 rows where 2 suffice, apparently because a window it inverted from carrier points lands an ulp over π/2. So the curved lane is not the standard. (likely; not traced by me)
- **Thin lemon panic.** The curved lane floors a strip whose three boundary points share one meridian at one row (`meridian_rows`). The chart table has no such floor. The floor belongs in the table. (likely)
- **Faces whose outer loop does not close (`OuterOpen`).** No face is lost. Corrected from the measurement's data: of the 48 face rows the chart lane refuses this way, the curved lane refuses 47 too. The one it meshes is the strutted cap, which tier 2 refuses. The lift's door is the one place a winding loop refuses, and the curved lane's two refusals of these faces retire into it. Your ruling (N) ("a chart singularity inside a face is a vertex of it") already covers the caps. Whether a seamless band should be valid at rest is the open PCERT row, and it does not bear on this unit. (sure)
- **No stored chart image (`LiftGap`).** Not a question. A finished body has every row, because the finish completes them, so these faces never went through the finish: hand-built witnesses, and one face re-charted in place under its old rows. Witnesses get built through the finish, and the mesher refuses typed. (likely)

**The final state (A).**
- `Lane` is planar or chart.
- Inside the chart lane, a face whose lift is two rows (`v`-constant rows joined by `u`-constant sides, or a rim and the apex) is walked. Every other face takes the lattice arm. The shape is read from the lift's image forms, not from carrier kinds.
- The chart table states once: the lattice steps; no step along a ruling; the pole condition with its least count; the strip's row floor.
- `curved.rs`, `walk::loop_polygon`, `pole_columns`, `grid_counts`, the `Rectangle` token and the split-side route fact all go.
- Still possible: the lattice arm's cone rows on non-rectangular cone faces, and their missing cap on columns × rows. Both are already filed, and neither is touched by this unit.
- Reversible: nothing a body stores changes.

**The other answers.**
- **B, stop at unit 4.** Keeps two readers of a loop's place, two lattice statements, and the curved lane's ulp-tipped rows. Its only merit is the cost of change.
- **C, A plus a rectangle fast path.** Recovers the 1.1–1.5× time on sphere and torus rectangles, but brings back a rectangle test in the route. It can be added later with a measurement in hand. I lean A.

**Text I would change.**
- `crates/mesh/README.md` `[mesh.sizing]`. The rule stands. Change three passages:
  - The lane list "(curved, trimmed, NURBS)" becomes: each chart's lattice step comes from its cell bound, at the coarsest step it allows at δ, and no step is laid along an axis the bound does not read (a ruling).
  - The rim-chord bullet reads the face's stored row (`Pcurve::speed_bound`) for every face.
  - `MAX_CORRECTION_ROUNDS` drops "and the curved lane".
- The unit's stopping rule (agent-written in the plan's commit) asks the wrong question: it makes the curved lane the standard. Replace it with an acceptance line: no rectangle takes more triangles than on the curved lane today, and fewer only where the cause is named.
- The unit's "every boundary point is on a lattice line" is false as measured and nothing needs it. Drop it.

**What is yours:** A, B or C, and the `[mesh.sizing]` wording. **Not questions:** that a cone face lays no rows; 3 pole columns rather than 4; the row floor; the unminted witnesses; winding loops.

## For the orchestrator

**What moved me.**
- **The ruled walk.** I had answered the cone by "turn the lattice arm's cone rows off and let the correction decide", with a measurement owed. The other report is right that a bare cone rectangle belongs on `Trim::Walked`. I checked `tessellate::route_of`: walked only behind `walk::splits_a_straight_side`, the switch branch going to `Structural`. I also checked `ruled_walk`'s proof and `trimmed::walkable`. The walk needs no correction and no rows. My rows-off argument now applies only to non-rectangular lattice-arm cones, which is the filed cone-rows issue and not unit 6.
- **The `OuterOpen` correction.** I had asked Ev to extend (N) to seamless bands as part of this decision. With 47 of 48 refused by both lanes, that is not needed here. It stays the PCERT row's question, and I withdraw it from this unit's asks.
- **Torus and lemon causes.** Accepted as likely. Neither is checked by me.

**What did not move me / where the reports differ.**
- On the pole rule, the stopping rule, `LiftGap` and the `[mesh.sizing]` re-cut, the two reports already agreed.
- The other report suggests keeping doubling if a least-count search is not simple. I hold the least count: the stopping bound is the same, and I found no reader of the property that doubling keeps every existing column. That needs to be confirmed at build.
- Option C: we agree to lean A.

**Checked and found wrong:** nothing in the other report. One thing is unverified: that `[one-way.places]` names the lift as a loop's canonical place. DESIGN has a clause `[one-way.places]` and a row "A loop's position in its face's chart | its lift", but I did not read its provenance.

**Owed before the `[ev]` PR** (the second measurement already running covers most of it):
- Ruled rectangles on `Trim::Walked`: counts, refusals, time, and how many of the 1,735 `walkable` declines. It reads carrier kinds (Line/Circle), so a cone rectangle with a spline-stored side would decline.
- The least pole count.
- Which refused faces are valid at rest.
- Re-check the 34 pins. The cone-strip pins, both allocation aborts and `DevelopedMerge` should fall away.

**Errors carried in my first report:** the statement that the curved lane meshes the 8 `OuterOpen` faces was the brief's reading, now corrected. I recommended "cone lays no rows by correction" when the walk is the emitter.
