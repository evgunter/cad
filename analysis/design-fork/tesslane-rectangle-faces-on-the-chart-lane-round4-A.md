**1. What moved me, and the split.**
- **The acceptance line.** The other report adds "no face of a body valid at rest that the curved lane meshes is refused". That is better than mine: it puts the thin lemon into the line itself. I adopt it.
- **The cone rows.** We agree on the facts. The rows stay on non-rectangular cone faces, they need a design pass of their own, and "no step is laid along a ruling" stays out of `[mesh.sizing]`. My page entry never contained that sentence.
- **Where we split: whether the page says anything about those rows until that design pass lands.**
  - *(i) Record them.* Under "The mesher's other constants", add one entry of kind *quality, and a debt*, the same kind as `BOUNDARY_CLEARANCE`. It says the rows are not sizing, move no bound, shape the triangulation where the correction alone runs out, and go when a cone face meshes without them. It names their issue.
  - *(ii) Leave the page silent* until the design pass.
- **Is my argument answered?** No. The other report answers a sentence I do not propose. The point that stands: after the re-cut, the rule says "each chart's lattice step comes from the bound on a triangle inside one cell". The cone's rows are a lattice line that bound does not ask for. Under (ii), ratified text says something working code contradicts, and the page shows no sign of it. The other-constants list exists for exactly that case: what the mesher lays that is not sizing, each entry naming its kind. (i) prejudges nothing about the design pass, and its entry is deleted when the pass lands.
- **The case for (ii):** it is one sentence less of text for Ev to ratify, about a thing that is due to change.
- **I lean (i).** It is one paragraph, and it is Ev's ruling.

**2. Claims of the other report I checked.**
- These figures re-derive from the round-3 sheet and are right:
  - 98 of 249 cells refuse (43 + 42 + 7 + 6 of 95 + 92 + 32 + 30);
  - 44 full-turn frusta (32 + 12);
  - through-apex faces take 4% of the triangles (0.044 total);
  - "98 or more points added".
- Also right:
  - `lattice_rows`' sentence that a rowless face near the apex "holds triangles truly past δ" is stale;
  - the abort in `quadric_pair_sections` is not caused by the cone rows.
- Not checked by me: `[one-way.places]` calling the second reader a defect, and the commit cited for the seam clause. In this checkout, `-S` found the clause at `73d30b0ea87`, a restore commit.
- I found nothing wrong.

**3. My `For Ev` changes** (the acceptance line and the (i)/(ii) ruling). Here it is whole.

## For Ev

**Recommendation (likely): do unit 6.** One lane, the chart lane, meshes every non-planar face, and it reads the face's place in its chart from the stored lift. The curved lane and its walk retire. Two conditions come first: the thin lemon meshes on the chart lane, and a cone or cylinder rectangle takes the chart lane's ruled walk.

**Terms.**
- *Lift*: a loop's stored chart images, placed end to end.
- *Curved lane*: `mesh::curved`, today's lane for rectangles of the chart's iso lines.
- *Chart lane*: `mesh::trimmed`, which meshes every other curved face. It has two emitters:
  - the *lattice arm*: lattice points plus a constrained triangulation, corrected wherever a triangle's certificate reads over δ. On a cone it works with the cone unrolled flat.
  - the *ruled walk*: joins a cylinder or cone face's two rows (its rims, or a rim and the apex) in order of angle. It has no lattice and needs no correction, and it carries a proof that every triangle is within δ.
- *Rows*: lattice lines of constant `v`.

**What the measurement shows.** It does not test "a rectangle is a case of the chart lane". It shows two things written twice: the lattice a chart lays, once per lane; and a loop's place in its chart, read from the lift and again by inverting the chart at edge points. Every difference measured is a line of the diff between those copies:
- **Cylinder and spindle faces:** equal on every face. Every mesh both lanes made is closed, wound and within δ.
- **85 sphere pole faces.** Both lanes guard one condition: no vertex held at two chart places with exactly one column between them. The curved lane cures it with the least count, 3 columns; the chart lane doubles to 4. Stepping by one instead of doubling equals the curved lane on every sphere face tried. **The rule is the least count.** (sure)
- **7 torus fillet quarter-bands.** The chart lane is coarser and still within δ. The curved lane's window, inverted from edge points, lands just over a quarter turn and tips a ceiling. So the curved lane is not the standard. (likely)
- **Cones, 29 times the triangles.** These are the lattice arm's cone rows, which their own doc says "move no bound". With the rows off, cone rectangles equal the curved lane except in two places: one guard row on full-turn frusta, and two short bands that refuse because the flat unrolling merges their points. The walk does neither. *[Pending the walk's run:]* on the walk, every cone and cylinder rectangle takes the curved lane's triangle count. (likely)
- **Refused faces.** Every body behind a chart-lane refusal is invalid at rest, except the thin lemon. The lemon is a public revolve, valid at rest, 16 triangles on the curved lane, and it panics on the chart lane. The likely cause is a missing floor: the curved lane lays one row on a strip whose boundary lies on one meridian, and the chart lane does not. (sure that the lemon is the only such body; likely on the cause)

**The final state.**
- **Route:** a plane, or the chart lane. `curved.rs`, the edge-point walk, the rectangle test, `pole_columns` and `grid_counts` go. Every boundary reads its stored row.
- **Emitters:** a cylinder or cone face whose lift is two rows is walked, with the shape read from the lift, not from edge kinds. Every other face takes the lattice arm.
- **The chart table states once:**
  - the steps from each chart's cell bound;
  - the pole guard, cured by the least count;
  - the one-row floor for a strip on one meridian.
- **Refusals:**
  - A loop that winds round its chart refuses in one place, the lift's door. No such face is valid at rest, and both lanes refuse them today under different names.
  - A face with no stored image refuses typed. The finish derives every image, so no body at rest reaches this.
- **Still possible afterwards:** the lattice arm's cone rows on non-rectangular cone faces. They are measured both ways:
  - with the rows on, they are far too many;
  - with them off, 98 of 249 cells refuse once the correction's six rounds run out, while the faces that mesh drop to as little as 4% of today's triangles.
  
  They need a design pass of their own. It is not this unit.
- **Consequences:** every swept face's bytes move once (the D9 goldens, the tour rows). Counts fall on the torus bands and hold elsewhere. Sphere, torus and spindle rectangles take 1.1 to 1.5 times the wall time. Reversible: nothing a body stores changes.

**The other answers.**
- **Stop at unit 4.** Keeps two readers of a loop's place and two lattice statements that drift. Its only merit is the cost of change.
- **A plus a rectangle fast path.** Wins back the 1.1 to 1.5 times wall time, at the price of a third emitter and a rectangle test in the route. It can be added later with a measurement in hand. I lean against it.

**Text I would change** (the page is yours, ratified).
1. **`crates/mesh/README.md` `[mesh.sizing]`.**
   - The rule's "Each lane (curved, trimmed, NURBS) chooses its grid step…" becomes "Each chart's lattice step comes from the bound on a triangle inside one cell of that lattice, the coarsest the bound allows at δ."
   - The rim-chord bullet reads every face's stored row (`Pcurve::speed_bound`), with no "on the curved lane".
   - `MAX_CORRECTION_ROUNDS` drops its lane names.
   - The page then names no lane and no emitter.
2. **The cone's rows. One ruling for you:**
   - *(i)* Add them to the page's other constants as *quality, and a debt*, beside `BOUNDARY_CLEARANCE`. The entry says they are not sizing, move no bound, shape the triangulation where the correction alone runs out (measured), and go when a cone face meshes without them.
   - *(ii)* Leave the page silent about them until their design pass.
   
   I lean (i). Otherwise the rule above reads as covering every lattice line, and working code contradicts it unannounced. Under neither choice does the page say "no step along a ruling": that is false of today's cone faces.
3. **The unit's stopping rule** ("if the chart lane cannot match the curved lane's density, stop at unit 4") was agent-written, and I found no words of yours on it. It makes the curved lane the standard. Replace it with:
   > No rectangle takes more triangles on the chart lane than on the curved lane today, and fewer only where the cause is named. No face of a body valid at rest that the curved lane meshes is refused. Where a face fails the first, the arm that breaks `[mesh.sizing]` is fixed for every face it takes. Where one fails the second, the question is whether validity admits it.
4. **The unit's "every boundary point is on a lattice line":** drop it. It is false as measured, and nothing needs it.

**Yours:** unit 6; the `[mesh.sizing]` wording; (i) or (ii).
**Not questions:** walking cone rectangles; 3 pole columns; the row floor; the unminted test bodies; winding loops.
**Separate, later:** what a non-rectangular cone face lays. Also the seamless band, which DESIGN's seam clause keeps valid and both lanes refuse today; it is a reach row of its own.

**Confidence.**
- Recommendation: likely.
- Pole rule: sure.
- Walked cone rectangles equal the curved lane: likely until measured.
- Lemon cause: likely.
- (i) over (ii): a lean.

## For the orchestrator

- **The marked sentence** is the cone bullet's "[Pending the walk's run]". When the walk lands:
  - If counts are equal and nothing refuses, drop the marker.
  - If `walkable` declines faces by edge kind, that is the planned change to read the lift.
  - If it declines them by shape, name the class.
  - If a walked bare rectangle refuses or reads over δ, come back to me: the walk's proof says it cannot.
- **Conditions of the unit:**
  - the lemon's cause, measured and then fixed;
  - the short cone band meshes on the walk;
  - the torus at δ ≥ its tube radius run through the validity tiers.
- **Issues to update:**
  - Cone-rows issue: append the rows-off numbers and raise it from P3. Every refusal is the budget's end, so the correction's point rule is in question alongside the rows. `lattice_rows`' "truly past δ" sentence is stale. A candidate cause to test is the flat-unrolling plane against the column-strip metric that won on cylinders.
  - Columns × rows cap issue: `quadric_pair_sections` aborts without the cone rows too; say so there.
- **Untraced, one line each before the PR:** the 50 cells with 9 against 8 columns (likely the same ulp tip; harmless with no interior nodes); the torus bands' two spans.
- **The only open difference with the other designer** is (i) against (ii) for the cone rows' page entry. It is written above as a ruling for Ev.
