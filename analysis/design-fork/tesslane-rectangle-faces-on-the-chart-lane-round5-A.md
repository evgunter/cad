None of the round-5 figures contradicts my section. What they change: the walk's count, the torus cause and the lemon's cause are now measured, so I state them as findings; the cone rows' page entry is now a recommendation, not a ruling between two choices; and the remaining refusals are named.

## For Ev

**Recommendation: do unit 6** (likely). One lane, the chart lane, meshes every non-planar face, and it reads where a face's boundary lies in its chart from the stored lift. The curved lane and its walk retire. One condition comes first: the thin lemon must mesh on the chart lane. Its fix is known (below).

**Terms.**
- *Lift*: a loop's stored chart images, placed end to end.
- *Curved lane*: `mesh::curved`, today's lane for rectangles of the chart's iso lines.
- *Chart lane*: `mesh::trimmed`, which meshes every other curved face. It has two emitters:
  - the *lattice arm*: a lattice of points plus a constrained triangulation, corrected wherever a triangle's certificate reads over δ. On a cone it works with the cone unrolled flat.
  - the *ruled walk*: joins a cylinder or cone face's two rows (its rims, or a rim and the apex) in order of angle. It has no lattice and needs no correction, and it carries a proof that every triangle is within δ.
- *Rows*: lattice lines of constant `v`.

**What the measurements show.** Every face the curved lane takes was meshed on both lanes at δ, 2δ and δ/2. That covers `mesh`'s suite, `sweep`'s meshing modules and the tour's budget set. The question is not whether a rectangle is a case of the chart lane. The finding is that two things are written twice:
- the lattice a chart lays, once per lane;
- where a loop lies in its chart: read from the lift, and again by inverting the chart at edge points.

Every difference measured is a line of the diff between those two copies:
- **Cylinders and cones, on the walk:** equal to the curved lane on every face. That is 2,930 of 2,930 cylinder cells and 643 of 643 cone cells in `mesh`, and 2,502 and 195 in `sweep`, at all three δ. No face refuses that the curved lane meshes, and the worst deviation is δ on both. The walk takes 0.3 to 0.5 of the curved lane's time. The earlier 29 times the triangles on cones came from sending them to the lattice arm, whose cone rows their own doc says "move no bound". (sure)
- **Spindles:** equal on every face.
- **Sphere pole faces (85).** Both lanes guard the same condition: no vertex held at two chart places with exactly one lattice column between them. The curved lane cures it with the least count, 3 columns. The chart lane doubles to 4. Stepping by one instead of doubling equals the curved lane on every sphere face tried. **The rule is the least count.** (sure)
- **Torus fillet quarter-bands (7).** Here the curved lane is the finer one, by 1.5 times. Its window, inverted from edge points, spans a quarter turn plus 10⁻¹⁴ to 6·10⁻¹⁴. At a step of exactly π/4 that rounds up to 3 rows. The lift's span is exactly π/2, which gives 2 gaps. So the curved lane is not the standard: the second reader makes dust. (sure)
- **The thin lemon.** Its spindle face is a strip whose boundary is one meridian, seen at both ends of the chart. The chart lane lays no row on it, so every triangle joins copies of one vertex and is dropped, and one chord gets no triangle. The curved lane floors such a strip at one row. The floor belongs in the chart table. (sure of the cause)
- **Every other face the chart lane refuses belongs to a body that is invalid at rest.** That covers hand-placed test bodies, a strutted cap, a cylinder re-charted under its old rows and a sense-flipped one. The curved lane refuses most of them too, under other names. One case is not settled: a torus meshed at δ at or above its tube radius, which has not been run through the validity tiers.

**The final state.**
- **Route:** a plane, or the chart lane. These go: `curved.rs`, the edge-point walk (`walk::loop_polygon`), the rectangle test in the route, `pole_columns` and `grid_counts`. Every boundary reads its stored row.
- **Emitters:** a cylinder or cone face whose lift is two rows is walked. Every other face takes the lattice arm. Over both suites `walkable` declines one face, a one-seam cone that the curved lane also refuses. It should read the shape from the lift rather than from edge kinds, so the route reads one thing.
- **The chart table states once:**
  - each chart's steps, from its cell bound;
  - the pole guard, cured by the least count;
  - the one-row floor for a strip on one meridian.
- **Refusals:**
  - A loop that winds round its chart refuses in one place, the lift's door. No such face is valid at rest.
  - A face with no stored image refuses typed. The finish derives every image, so only an unfinished body reaches that refusal.
- **Still possible afterwards:** the lattice arm's cone rows on cone faces that are not rectangles. They were measured both ways:
  - With the rows on, they are far too many.
  - With them off, 98 of 249 cells refuse once the correction's six rounds run out. Every one of those refusals is the budget ending.
  - Where the rowless faces do mesh, they take as little as 4% of today's triangles.

  They need a design pass of their own. That pass is not part of this unit.
- **Consequences:**
  - Every swept face's bytes move once (the D9 goldens and the tour rows).
  - Counts fall on the torus bands and hold everywhere else.
  - Ruled rectangles mesh 2 to 3 times faster. Sphere, torus and spindle rectangles take 1.1 to 1.5 times the curved lane's time.
- **Reversible:** nothing a body stores changes.

**The other answers.**
- **Stop at unit 4.** Keeps two readers of a loop's place and the dust the second one makes, plus two lattice statements that drift. Its only merit is the cost of the change.
- **A plus a rectangle fast path.** Wins back the 1.1 to 1.5 times on sphere and torus rectangles. The price is a third emitter and a rectangle test back in the route. It can be added later with a measurement in hand. I lean against it.

**Text I would change** (the page is ratified, so this is yours to approve).
1. **`crates/mesh/README.md`, `[mesh.sizing]`.**
   - The rule's sentence "Each lane (curved, trimmed, NURBS) chooses its grid step…" becomes: "Each chart's lattice step comes from the bound on a triangle inside one cell of that lattice, the coarsest the bound allows at δ."
   - The rim-chord bullet reads every face's stored row (`Pcurve::speed_bound`), with no "on the curved lane".
   - `MAX_CORRECTION_ROUNDS` drops its lane names.
   - The page then names no lane and no emitter.
2. **The cone's rows, under the page's other constants**, as *quality, and a debt*, beside `BOUNDARY_CLEARANCE`. The entry says:
   - they are not sizing and move no bound;
   - on cone faces that are not rectangles they shape the triangulation where the correction alone runs out, with the rows-off measurement as the evidence;
   - they go when such a face meshes without them.

   Without this entry, the rule above reads as covering every lattice line, and working code contradicts it unannounced. The page does not say "no step along a ruling", because that is false of today's cone faces.
3. **The unit's stopping rule** ("if the chart lane cannot match the curved lane's density, stop at unit 4"). It was agent-written, and I found no words of yours on it. It makes the curved lane the standard, which it is not on the torus bands. Replace it with:
   > No rectangle takes more triangles on the chart lane than on the curved lane today, and fewer only where the cause is named. No face of a body valid at rest that the curved lane meshes is refused. Where a face fails the first, the arm that breaks `[mesh.sizing]` is fixed for every face it takes; where one fails the second, the question is whether validity admits it.
4. **The unit's "every boundary point is on a lattice line":** drop it. It is false as measured, and nothing needs it.

**Yours to decide:** unit 6 itself, and the `[mesh.sizing]` wording, including the cone rows' entry.

**Not questions:** walking cone and cylinder rectangles; 3 pole columns; the row floor; the unminted test bodies; loops that wind.

**Separate, later:**
- what a cone face that is not a rectangle lays;
- the seamless band. DESIGN's seam clause keeps it valid, both lanes refuse it today, and it is a reach row of its own.

**Confidence.**
- The recommendation: likely.
- Walked ruled rectangles equal the curved lane: sure.
- The pole rule, the torus cause, the lemon cause: sure.
- Every other refused body is outside validity: sure, except the large-δ torus, which has not been probed.

## For the orchestrator

New since round 4:
- **The large-δ torus is still unprobed.** Run it through the tiers. If it is valid at rest, its `FoldedTriangle` refusal becomes a second condition of the unit, alongside the lemon.
- **The lemon's fix** is the one-row floor in the chart table for a strip whose boundary is one meridian at both chart ends. Append the measured cause to `a-thin-lemon-rectangle-on-the-chart-lane-leaves-a-chord-segment-uncovered`.
- **`quadric_pair_sections::a_loops_edges…`** still aborts with rectangles on the walk, so it is no ruled rectangle's lattice. Put that on the columns-times-rows cap issue and trace it there. It does not block the unit, since the abort is not caused by the move. Confirm that it also aborts on main before saying so in the PR.
- **Pins:** 28 fail with rectangles walked, none of them newly. Expect the D9 goldens and the tour rows to re-baseline, and the curved-lane-subject rows to retire with the lane.
- **The tour's run of the walk arm** is still building. If any tour face differs from the curved lane, the cylinder and cone line of For Ev needs one more line.
- **Off-question row:** the curved lane's ulp-tipped torus rows on main (1.5 times the triangles on 7 faces) close with unit 6. File a row only if unit 6 waits.
