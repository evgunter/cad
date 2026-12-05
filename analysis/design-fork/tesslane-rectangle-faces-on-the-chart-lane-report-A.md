## For Ev

**Recommendation (likely): do unit 6 and retire `curved.rs` and the walk.** Before the move, fix the two chart-lane arms that the measurement shows are wrong, and fix them for every face, not only for rectangles. Answer "what is the domain of a loop that does not close" with your ruling (N) from 2026-09-18, extended, and not in the mesher. Replace the unit's stopping rule.

**What the measurement is evidence of (premise check).** It is not evidence against "a rectangle is a case of the chart lane". Cylinder and spindle faces come out identical on both lanes, every face. Sphere and torus faces match except at one rule each. Every mesh is closed, wound and within δ on both lanes. What it shows is two places where the chart lane breaks `[mesh.sizing]` on all faces, rectangles being simply where the curved lane makes that visible:

- **Cone rows.** The chart lane's cone arm (`AnalyticRow::lattice_rows`) lays rows. Its own steps give `hv = ∞`, because a cone is ruled, and its doc calls the rows "the rule's choice": they "shape the triangulation and move no bound". They were kept because, before the correction pass existed, a rowless non-rectangular cone could hold triangles past δ. The cylinder arm shed exactly these rows in PR 7526 once the correction was on cylinders. Since PR 7615 the correction is on every chart, so by `[mesh.sizing]` ("never does something extra") the rows are now extra work. That is the whole 29× on cones, the 5.4 GB needle frustum, and the 2.5–6× time. (sure that the rows are the difference; likely that nothing needs them.)
- **The pole column count.** Both lanes guard the same thing (issue #678's fan: an id held at two places with exactly one lattice column between them). The curved lane's `pole_columns` takes 2→3, the smallest count that clears it. The chart lane's `repeat_columns` doubles, 2→4. Doubling overshoots for no reader: nothing uses the "keeps every column" property it buys. (likely)

**What each answer leaves true, as final states.**

*A. One lane, arms fixed first (recommended).*
- **A cone lays no rows**, the same as a cylinder: `lattice_rows` is empty on every ruled chart (`chart_table::ruled` already names them both). A cone face is the CDT of its boundary chord points in the lattice metric, with the certificate and correction deciding. On a rectangle this is the curved lane's mesh: with no row there is no interior node, so the columns lay nothing. Nothing would then be left for the issue about rim points landing "off the lattice columns" (1,112 faces) to be about.
- **One pole rule**: the smallest `nu' ≥ nu` that leaves no repeated id with exactly one column between its copies. `repeat_columns` steps up one at a time instead of doubling. It ends for the same reason the doubling does (once the spacing is under half the shortest span). On a rectangle it equals `pole_columns`.
- `curved.rs`, `walk.rs`, `pole_columns`, `grid_counts` and the curved-lane doors retire. Every boundary reads its stored row's `Pcurve::speed_bound`.
- What it leaves open: correction rounds on near-apex non-rectangular cones once the rows are gone. Today's rows exist for those faces, and `MAX_CORRECTION_ROUNDS` is a budget, not a proof. That has to be measured before (A) is final.
- Reversible: yes. Rows are one match arm.

*B. Stop at unit 4 (the unit's own rule).*
- Two lanes, two pole rules, two readers of a loop's place in its chart.
- The cone-row defect stays live on every non-rectangular cone face, which is where the needle allocation also bites on main.
- It keeps a curved lane that meshes bodies validity does not admit (below).
- Against `[mesh.sizing]`, it is strictly worse than A.

*C. Move rectangles as built.* This would ship the cone rows onto 1,735 faces. Rejected.

**Domain of a face whose outer loop does not close (`OuterOpen`).** This is not the mesher's question, and the answer is mostly written already.
- Your ruling (N) says the seamed form is the only one: a chart singularity inside a face is a vertex of it. Validity refuses a rim-only cap (restfront, PR 6054), and import normalizes four seamless forms. So the sphere and cone caps bounded by one rim, the one-rim cylinder and the strutted cap are bodies outside the kernel's form. The chart lane refusing them typed is correct, and the curved lane meshing them is a door nothing needs. (likely; that the 8 faces are of that kind is read from the test names.)
- The remaining live case is the seamless band: no singularity, loops that each wind once. It is built only through the Euler doors, and it passes validity today (PCERT row `a-seamless-band-mints-and-passes-tier-3…`).
- **Yours to decide:** extend (N) to "every loop of a face closes in its chart". Validity would refuse a seamless band, and `OuterOpen` would become a guard no valid body reaches. The alternative is that `topo::face_lift` closes a winding loop with a virtual cut line. I lean towards the extension: it is (N)'s own reasoning, and it keeps one form for every downstream reader. It is your ruling that it extends, and you called (N) provisional.

**A face that stores no chart image** is not a question. DESIGN `[topology.tiers]` has the finish complete every pcurve row before a body is at rest. A `LiftGap` is therefore either an unfinished input (the five hand-built witnesses, which mint first, as the unit already says) or a finish defect, which gets traced and fixed where it starts. The mesher refuses it typed.

**Text I would change.**
- `crates/mesh/README.md` `[mesh.sizing]`. The rule stands. Its lane list "(curved, trimmed, NURBS)" becomes one lane whose chart rows (analytic and spline) each choose steps. The rim-chord bullet's "on the curved lane an iso circle…" goes, so every boundary reads its stored row's speed bound. Add one line that a ruled chart lays no rows, because a row adds triangles and moves no bound. This is the cylinder's and cone's argument stated once, not per arm.
- The unit's stopping rule ("if the chart lane cannot match the curved lane's density… stop at unit 4"). It was agent-written in the plan's commit `f31f71b51f5`; I found no words of yours on it. It asks the wrong question, because it makes the curved lane the standard. Replace it with: "Where the chart lane is denser on a face, find the arm that breaks `[mesh.sizing]` and fix it for every face. Where it refuses a face the curved lane meshes, ask whether validity admits that face."
- `chart_table` docs: the cone half of `lattice_rows`, and `lattice_steps`' cone row step, go.

**What is yours:** unit 6 itself (it re-baselines D9 and the tour), the `[mesh.sizing]` re-cut, and the (N) extension to seamless bands.

**What is not a question:**
- the pole count (the coarsest is the rule)
- the cone rows (the ratified rule already decides them)
- `LiftGap` (the at-rest contract)
- time per face (1.1–1.5× off cones). It is noted, and it does not rank final states.

**Confidence:**
- the recommendation: likely
- cone rows being extra work now: likely, pending the near-apex correction measurement
- pole rule: likely
- (N) covering the rim-only caps: likely
- the seamless band: unsure (yours)

## For the orchestrator

**Measurement owed before the `[ev]` PR goes out**, the one already filed on `a-cone-and-a-spline-cylinder-keep-the-rows-a-cylinder-face-no-longer-lays`:
- Run the cone rows off, with the correction on, over `mesh` and `sweep`'s meshing modules at three ε. Report refusals, correction rounds (against the budget of 6) and triangles, on every cone face, not only rectangles. Name near-apex and near-cylinder cones apart.
- The `lattice_rows` doc's warning ("a face ending near its apex holds triangles truly past δ") was written before correction existed. That is the case to watch.
- If cones exhaust the budget there, the fallback is not graded rows on every face. It is rows only where the CDT reaches far round the axis, and that needs a designer pass of its own.

**The other chart-lane refusals on curved-lane faces** have to be resolved or ruled invalid before the move. All are arm defects, not evidence against one lane:
- the thin lemon's uncovered apex-to-apex chord (filed)
- `split_rulings::a_cone_band_shorter_than_the_developments_resolution_meshes` → `DevelopedMerge`. The rows named "DevelopedMerge" are closed. Check whether rowless cones still go through the development path. If they do, file it.
- `the_one_face_ball::a_slit_between_the_tips_is_not_the_strip` → `SelfTouchingTrimLoop`. Check whether that body is valid at rest.
- the extreme torus (δ above the tube radius) → `FoldedTriangle`.
- the product cap (filed). It is still worth having after the rows go, because it is structural for every arm.

**Not checked:**
- Which of the 8 `OuterOpen` faces are valid at rest. I read test names and `pins-mesh.md`. The strutted cap is in the list and is tier-2 invalid. `wrap_tip_hemisphere` (the valid seamed cap) appears to pass on the chart lane, but confirm that. If any valid face's lift reads as winding, that is a `topo` lift/joint defect (`joint.rs` promises "a whole turn where the loop leaves along the edge it arrived on"), not a domain question.
- The D9 corpus cylinder body with `LiftGap` (9 faces), called "re-charted" in the brief. I did not trace it. Under DESIGN's finish contract it is either a corpus entry that was never finished or a finish defect, and it needs its own row.

**Errors in the brief.** "Every boundary point is on a lattice line", the unit's framing of the rectangle case, is not the mechanism. The chart lane does not need boundary points on lattice lines, only the clearance rule. On ruled charts with no rows the columns lay nothing at all.

**Provenance.** The `[mesh.sizing]` rule's oldest hit, with this checkout's history, is merge #6371, so its origin is not confirmed here. Ruling (N) is Ev's, in chat, recorded in `work/tesslane/rim-only-sphere-cap-panics-at-census.md` and `work/restfront/validity-refuses-an-interior-chart-singularity.md` (PR 6054). The plan's line "The interior-pole form Ev tabled is not needed…" agrees with recommendation A.
