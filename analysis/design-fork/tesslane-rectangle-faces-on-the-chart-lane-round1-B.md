## For Ev

**Recommendation (likely), unchanged in direction and sharper in content: do unit 6.** One lane meshes every non-planar face from the face's stored lift, and the chart table states each chart's lattice once, for every face and not only for rectangles. The two reports agree on that, on the pole rule, on the faces with no stored image, and on replacing the unit's stopping rule. They differ on two points, below; on one I moved and on one I did not.

Terms. *Lift*: a loop's stored chart images placed end to end. *Curved lane*: `mesh::curved`, today's iso-rectangle lane. *Chart lane*: `mesh::trimmed`. *Lattice arm*: the chart lane's lattice plus constrained triangulation; on a cone it triangulates in the cone's development (the cone unrolled flat). *Ruled walk*: `mesh::ruled_walk`, the chart lane's other emitter since PR 7096, which joins a cylinder or cone face's two rows (its rims, or a rim and the apex) in order of angle, with no lattice, no triangulation step and no development. *Seamless band*: a cylinder or cone wall with no seam edge, so each of its two loops winds the axis once.

### What the measurement is evidence of

Two things are written twice: the lattice a chart lays (`curved::grid_counts` against `chart_table::AnalyticRow::lattice_rows` with `trimmed::repeat_columns`), and a loop's place in its chart (the stored lift against `walk::loop_polygon`, which inverts carrier points). Each triangle difference is a line of that diff, and `[mesh.sizing]` already says which copy is right:

| difference | right copy |
|---|---|
| cone rows (1,639 faces, the 5.4 GB lattice) | none: `AnalyticRow::steps` gives no step along a ruling, and the rows' own doc says they "move no bound" |
| pole columns, 2 to 3 against 2 to 4 (85 sphere faces) | the least count that clears the condition: 3 |
| 7 torus fillet quarter-bands, curved lane 1.5 times finer | the chart lane: the walk's window lands an ulp over a quarter turn and tips a ceiling; the lift has the span exactly (likely) |
| thin lemon panic | the curved lane's one-row floor for a strip whose boundary is one meridian; the chart table lacks it (likely) |

### Where I moved

1. **Fix the arms for every face, not only rectangles.** I had left the cone rows on non-rectangular faces to their open issue. The other report is right that the final state is one sentence: a ruled chart lays no rows on any face. It stays pending the measurement now running (cone rows off, correction on, every cone face).
2. **A loop that winds its chart.** I had filed all of it under the interior-pole form you tabled. That was too coarse. A pole inside a face is settled: DESIGN `[topology]` makes it a vertex of the face, so no valid body holds one. The only winding loops that pass the finish are the seamless cylinder and cone bands (`mesh/tests/lift_probes.rs`' module doc), and those are valid today. The other report found that; I had not.

### Where I did not move

3. **A cone rectangle is walked, not triangulated.** The other report says a rowless cone face is "the CDT of its boundary chord points in the lattice metric" and "on a rectangle this is the curved lane's mesh". Checked and wrong on the mechanism (sure): the chart lane triangulates a cone in its development (`AnalyticRow::development`), and the development merges points it cannot tell apart, refusing `DevelopedMerge`. That refusal reads boundary points, not rows, so taking the rows off does not remove it: a short cone band the curved lane meshes still refuses. Unit 4c measured exactly this choice on two-row faces before building: no rows with refinement meshed 568 of 635 cones at up to 102 times the triangles (one refinement rule, before PR 7615's correction); no rows with a held edge refused every cell the development merges; the walk meshed every cell. The other report does not mention the walk, which is where a rectangle with a split side goes today. Without it, a plain cone rectangle would go through the development while the same face with a split side is walked: the plain face would be the worse served. So:
   - a ruled face whose loop is two rows is walked, a bare side being a side with no points on it (count equal to the curved lane's by construction, likely pending the run);
   - every other ruled face is the rowless triangulation with the correction, pending the measurement.
4. **Do not extend ruling (N) to refuse the seamless band** (likely). The other report leans to "every loop of a face closes in its chart", with validity refusing a seamless band. That reverses a later clause of yours. DESIGN `[topology]`, written by the `[ev]` commit of 2026-10-06, after (N) of 2026-09-18 and already containing (N) as its exception: "a wall keeps the cuts its author wrote: the kernel adds none", except at a knot crease and at a chart singularity. A seamless band is a wall whose author wrote no cut. The coherent states are:
   - *keep the clause*: the band stays valid, and the one reader of a loop's place (`topo`'s `face_lift`) answers a winding outer loop on a chart with no singular row there as the strip between its two loops, cut where the reader chooses and stored nowhere. The clause already calls a seam's place conventional.
   - *change the clause*: every wall on a closed chart carries a seam, import and the Euler doors add one, and the rows that build and measure seamless pipes go.
   I lean to keeping it. Either way **this is not unit 6's question**: both lanes refuse a seamless band today (`MeridianFreeCurvedFace` on one, `OuterOpen` on the other), and unit 6 only turns two refusal names into one. It is a reach row of its own, and needs you only if someone wants the clause changed.

### The final state I recommend

- **Route**: plane, or the chart lane. `mesh` asks no rectangle door. `curved.rs`, `walk::loop_polygon` and its helpers, the `Rectangle` token and the split-side route fact go. Every boundary reads its stored row.
- **Chart table, one statement per chart**: no rows on a ruled chart; the pole-column condition as `repeat_columns` states it, cured by the least count; the strip's row floor.
- **Emitters inside the lane**: the ruled walk for a two-row ruled face; the lattice arm for the rest.
- **Refusals**: a winding loop refuses at the lift's door, in one place; a face with no stored row refuses `DomainUnread { Gap }` (the finish completes every row, DESIGN `[topology.tiers]`), and the hand-built witnesses mint first.
- Leaves possible: two emitters chosen by a shape fact; the development's merge limit on non-rectangular cone faces; the seamless band unmeshed, as today.
- Consequences: every swept face's bytes move once; counts fall on the torus bands and hold elsewhere; sphere, torus and spindle rectangles take 1.1 to 1.5 times the wall time. Reversible: nothing a body stores changes.
- Stopping at unit 4 keeps the second reader DESIGN `[one-way.places]` calls a defect and two lattice statements that drift. Moving rectangles as built ships the cone rows. Neither is close.

### Text I would change

1. **`crates/mesh/README.md` `[mesh.sizing]`** (yours, the S29 `[ev]` commits). The two reports' wordings say the same thing; mine, merged with the other's:
   - the rule's subject becomes the chart: "Each chart's lattice step comes from the bound on a triangle inside one cell of that lattice, the coarsest the bound allows at δ; along an axis the bound does not read (a ruling) no step is laid, since a row there adds triangles and moves no bound";
   - the rim-chord bullet reads the face's stored row, with no "on the curved lane";
   - `MAX_CORRECTION_ROUNDS` drops its lane names.
   The page then names no lane and no emitter, which fits your answer on PR 7046 as the unit 4c file records it.
2. **The unit's stopping rule** (agent-written, commit `f31f71b51f5`; neither report found words of yours on it). Take the other report's replacement and add one clause: "Where the chart lane is denser on a face, find the arm that breaks `[mesh.sizing]` and fix it for every face; where it is coarser and within δ, the curved lane was the one too fine; where it refuses a face the curved lane meshes, ask whether validity admits that face."
3. **The unit's "every boundary point is on a lattice line"** is not the mechanism, and both reports say so.

### Yours, and not a question

- **Yours**: unit 6 itself, and the `[mesh.sizing]` wording.
- **Not questions**: cone rows, the pole count, the row floor, the unminted witnesses, which emitter a cone rectangle takes (measured in unit 4c, and no rule about how triangles are made goes on the page).
- **Separate, and yours only if the clause is to change**: the seamless band.

## For the orchestrator

**The fact sheet** matches what I read from the same file; nothing to add to its table. It answers the other report's "the curved lane meshing them is a door nothing needs": the curved lane refuses 47 of the 48.

**Claims of the other report I checked.**
- Wrong: "CDT in the lattice metric" on a cone. `AnalyticRow::development` and `SphereTrimCause::DevelopedMerge`'s doc in `types.rs` (the merge is of loop points, "a ruling side so short that all of it is one point"); unit 4c's closing table in `a-ruled-face-with-a-split-side-...md`.
- Wrong lean, right finding: the (N) extension. `docs/DESIGN.md` `[topology]`, "A seam is a property of a face" bullet; `git log -S"keeps the cuts its author wrote"` gives `bfe06c69205`, `[ev]`, 2026-10-06. The same section says a chart reader "reads the loops as stored, seams and wrap edges as the chart's cuts", which gives a band with no seam no cut to read: that is the gap, stated in ratified text.
- Right: `[topology.tiers]` has the finish complete the rows (the at-rest row of `[one-way.places]`); the stopping rule's commit; (N) recorded in `rim-only-sphere-cap-panics-at-census.md` as provisional and in chat. Note (N) has since reached DESIGN through the seam clause, so "provisional, kept out of DESIGN" is stale on that file.
- Its unchecked items, from the data: the D9-corpus `LiftGap` faces all have `off.ok` false (the curved lane refuses them too; they are the witnesses expected to refuse), so no finish defect is in evidence. The slit ball's `SelfTouchingTrimLoop` face is refused by the curved lane too, and its test's doc puts the body outside `tessellate`'s contract. `wrap_tip_hemisphere` meshes on both lanes, 105 triangles each at base δ (first rows of the data file).

**What the running measurement should also report**, to settle point 3 by data instead of by unit 4c's older numbers: on two-row cone faces, the walk against the rowless lattice arm with today's correction: refusals (`DevelopedMerge` named apart), correction rounds, triangles. If the rowless arm now meshes every two-row face at the walk's count with no merge refusal, the stronger final state is to retire the walk too and keep one emitter; I would change my recommendation on that evidence. Unit 4c's numbers make it unlikely.

**Not checked.** Whether a torus can carry a seamless band that finishes (`lift_probes` names cylinder and cone only). Whether any import path or sweep door produces a seamless band today, or only the Euler doors; the `pcert` row `a-seamless-band-mints-and-passes-tier-3-...` says only the latter is known. The torus and lemon causes remain inferred from counts and docs, as in my first report.

**For the `[ev]` PR's shape.** One question (unit 6 with the `[mesh.sizing]` wording). The seamless band should not ride on it: put the finding on the `pcert` row and on `a-trimmed-sphere-face-holding-a-pole-inside-it-refuses`, whose "pole inside" half is now answered by DESIGN and whose body should say so.
