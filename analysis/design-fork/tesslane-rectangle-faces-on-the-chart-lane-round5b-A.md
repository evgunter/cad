The addendum contradicts one sentence of my round-5 section, "counts fall on the torus bands and hold everywhere else". It also adds two conditions to the unit. The direction is unchanged. The full section follows, since three passages move: the torus finding, the conditions and the consequences.

## For Ev

**Recommendation: do unit 6** (likely). One lane, the chart lane, meshes every non-planar face, reading the face's place in its chart from the stored lift. The curved lane and its walk retire. Three things are fixed first, in the chart lane and for every face it takes:
- the thin lemon;
- two torus families on which the chart lane takes more triangles than the curved lane.

**Terms.**
- *Lift*: a loop's stored chart images, placed end to end.
- *Curved lane*: `mesh::curved`, today's lane for rectangles of the chart's iso lines.
- *Chart lane*: `mesh::trimmed`, which meshes every other curved face. It has two emitters:
  - the *lattice arm*: lattice points plus a constrained triangulation, corrected wherever a triangle's certificate reads over δ. On a cone it works with the cone unrolled flat.
  - the *ruled walk*: joins a cylinder or cone face's two rows (its rims, or a rim and the apex) in order of angle. It has no lattice and no correction, and it has a proof that every triangle is within δ.
- *Rows*: lattice lines of constant `v`.
- *Fold cure*: the chart lane's pass that adds points where a triangle folds over in the chart.

**What the measurements show.** Every face the curved lane takes was meshed on both lanes at δ, 2δ and δ/2. That covers `mesh`'s suite, `sweep`'s meshing modules and the tour's budget set. They do not test "a rectangle is a case of the chart lane". They show two things written twice: the lattice a chart lays, once per lane; and a loop's place in its chart, read from the lift and again by inverting the chart at edge points.

- **Cylinders and cones, on the walk.** Equal to the curved lane on every face: 2,930 of 2,930 cylinder cells and 643 of 643 cone cells in `mesh`, 2,502 and 195 in `sweep`, at all three δ. No face refuses that the curved lane meshes, the worst deviation is δ on both lanes, and the walk takes 0.3 to 0.5 of the curved lane's time. The earlier 29 times the triangles on cones came from sending them to the lattice arm, whose cone rows "move no bound" by their own doc. (sure)
- **Spindles.** Equal on every face.
- **Sphere pole faces (85).** Both lanes guard one condition: no vertex held at two chart places with exactly one column between them. The curved lane cures it with the least count, 3 columns; the chart lane doubles to 4. Stepping by one equals the curved lane on every sphere face tried. **The rule is the least count.** (sure)
- **Torus, 558 rectangles in `mesh`.** 536 are equal and 20 take fewer triangles on the chart lane. All 201 in `sweep` are equal.
  - **The 20 with fewer** are fillet quarter-bands. The curved lane's window, inverted from edge points, spans a quarter turn plus up to 6·10⁻¹⁴. At a step of exactly π/4 that rounds up to 3 rows where the lift's exact π/2 gives 2. So the curved lane is not the standard: the second reader makes dust. (sure)
  - **2 take more.**
    - A full-turn, half-tube torus at δ 0.18 to 0.7 takes 2.5 to 7.6 times the triangles. The lattice is the same; the chart lane's fold cure adds 146 to 474 points where the curved lane's mesh of the same face has no fold. It is probably kin to the torus at δ at or above its tube radius, which refuses `FoldedTriangle` on the chart lane only.
    - A full-turn band takes 4 more triangles at every δ (302 against 298).
    - Both are within δ, with the same worst deviation as the curved lane. Neither is traced. Under the acceptance line below, each is a defect of the lattice arm, traced and fixed for every torus face before the move. (sure of the counts; the causes are not known)
- **The thin lemon.** Its spindle face is a strip whose boundary is one meridian, seen at both ends of the chart. The chart lane lays no row there, so every triangle joins copies of one vertex and is dropped, and one chord gets no triangle. The curved lane floors such a strip at one row, and that floor belongs in the chart table. It is the one body found that is valid at rest, meshes on the curved lane and fails on the chart lane. (sure)
- **Every other face the chart lane refuses belongs to a body invalid at rest:** hand-placed test bodies, a strutted cap, a cylinder re-charted under its old rows, a sense-flipped one. The torus at δ at or above its tube radius has not yet been run through the validity tiers.

**The final state.**
- **Route.** A plane, or the chart lane. These go: `curved.rs`, the edge-point walk (`walk::loop_polygon`), the rectangle test in the route, `pole_columns`, `grid_counts`. Every boundary reads its stored row.
- **Emitters.** A cylinder or cone face whose lift is two rows is walked, with that shape read from the lift and not from edge kinds. Every other face takes the lattice arm.
- **The chart table states once:**
  - the steps from each chart's cell bound;
  - the pole guard, cured by the least count;
  - the one-row floor for a strip on one meridian.
- **Refusals.**
  - A loop that winds round its chart refuses in one place, the lift's door. No such face is valid at rest.
  - A face with no stored image refuses typed. The finish derives every image.
- **Still possible afterwards: the lattice arm's cone rows on cone faces that are not rectangles.** Measured both ways:
  - with the rows on, they are far too many;
  - with them off, 98 of 249 cells refuse once the correction's six rounds run out, and where the faces do mesh they take as little as 4% of today's triangles.
  
  They need a design pass of their own, which is not part of this unit.
- **Consequences.**
  - Every swept face's bytes move once (the D9 goldens, the tour rows).
  - Counts fall on the quarter-bands and hold on every other face. The two torus families above are fixed first, so nothing rises.
  - Ruled rectangles mesh 2 to 3 times faster; sphere, torus and spindle rectangles take 1.1 to 1.5 times longer.
- **Reversible.** Nothing a body stores changes.

**The other answers.**
- **Stop at unit 4.** Keeps two readers of a loop's place and the dust the second makes, and two lattice statements that drift. It also leaves the two torus defects live on every torus face that is not a rectangle, which the lattice arm already takes. Its only merit is the cost of the change.
- **A plus a rectangle fast path.** Wins back the 1.1 to 1.5 times, and would sidestep the two torus families on rectangles only. The price is a third emitter and a rectangle test in the route. It can be added later with a measurement. I lean against it.

**Text I would change** (the page is yours, ratified).
1. **`crates/mesh/README.md` `[mesh.sizing]`.**
   - "Each lane (curved, trimmed, NURBS) chooses its grid step…" becomes "Each chart's lattice step comes from the bound on a triangle inside one cell of that lattice, the coarsest the bound allows at δ."
   - The rim-chord bullet reads every face's stored row (`Pcurve::speed_bound`).
   - `MAX_CORRECTION_ROUNDS` drops its lane names.
   - The page then names no lane and no emitter.
2. **The cone's rows go under the page's other constants**, as *quality, and a debt*, beside `BOUNDARY_CLEARANCE`. The entry says:
   - they are not sizing and move no bound;
   - on cone faces that are not rectangles they shape the triangulation where the correction alone runs out (measured);
   - they go when such a face meshes without them.
   
   Without this entry the rule reads as covering every lattice line, and working code contradicts it unannounced.
3. **The unit's stopping rule** ("if the chart lane cannot match the curved lane's density, stop at unit 4") is agent-written; I found no words of yours on it. Replace it with:
   > No rectangle takes more triangles on the chart lane than on the curved lane today, and fewer only where the cause is named. No face of a body valid at rest that the curved lane meshes is refused. Where a face fails the first, the arm that breaks `[mesh.sizing]` is fixed for every face it takes; where one fails the second, the question is whether validity admits it.
   
   The two torus families fail the first clause and the lemon fails the second. All three are named in the unit as its conditions.
4. **The unit's "every boundary point is on a lattice line"**: drop it. It is false as measured, and nothing needs it.

**Yours:** unit 6, and the `[mesh.sizing]` wording, including the cone rows' entry.

**Not questions:**
- walking ruled rectangles;
- 3 pole columns;
- the row floor;
- that the two torus families are fixed rather than accepted;
- the unminted test bodies;
- loops that wind.

**Separate, later:**
- what a cone face that is not a rectangle lays;
- the seamless band, which DESIGN's seam clause keeps valid and both lanes refuse today; it is a reach row of its own.

**Confidence.**
- The recommendation: likely.
- Ruled rectangles walked equal: sure.
- The pole rule, the quarter-band cause, the lemon cause: sure.
- The two torus families: sure of the counts, unknown causes.
- Every other refused body outside validity: sure, except the large-δ torus.

## For the orchestrator

New since round 5:
- **File two issues** under TESSLANE, each a condition of unit 6:
  - **The fold cure on the half-tube torus.** `review_m2_pr6_errors::survives_certificate_exceeded_unreachable_over_body_sweep`, δ 0.18 to 0.7: the same lattice as the curved lane, 146 to 474 fold points, and no fold on the curved lane. Trace it together with the large-δ `FoldedTriangle` torus. They are likely one cause: δ large against the tube, where the chart triangulation folds and the curved lane's grid CDT does not.
  - **4 extra triangles on the full-turn band.** `join::tests::every_lane_reads_the_pieces_of_its_split`, at every δ, with 96 nodes laid and no cure points. Compare the two meshes' boundary points and node sets first. Expected suspects: a lattice node the curved lane does not lay, or the 1/16 boundary clearance.
- **Both defects also reach torus faces on main that are not rectangles.** The fix lands for every face, as the acceptance line says.
- **Unit file:** list the lemon and these two as the unit's named conditions, and the large-δ torus's tier probe as a fourth if it proves valid at rest.
