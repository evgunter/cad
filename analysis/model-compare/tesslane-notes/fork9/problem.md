# The problem: a loop vertex at a chart's singular point, and who says its chart point

You are a designer. Read `docs/prompts/designer.md` in full first; it binds you. This is the statement of the PROBLEM. The options are yours to find.

## Where to read

A checkout is at `/root/.local/share/cad-work/tesslane-fork8` (detached at `9cc85e7b822`, a side branch of TESSLANE's unit 6, PR 8613, whose reviews are in and whose fix pass is running). Read it; do not edit it, build in it, or push from it. Read no branch under `analysis/`, no pull request's comment thread, and nothing else under `/root/.local/share/cad-work/`. You may run `git log`, `git show` and `rg` there. The unit's base is `a567e859fd` (`git show a567e859fd:<path>` reads the tree before the unit; `crates/mesh/src/curved.rs` and its `loop_polygon` exist there and not on the head).

- `docs/DESIGN.md` `[one-way.places]`, the row "A loop's position in its face's chart" (written 2026-11-15 in an `[ev]` PR, `0af698df45c`): "its lift (`topo::pcurves::Lift`): one joint decision (`decide_joint`), read from the stored rows or decided at a band, as the caller names; every window, hull and winding a method on it, and every joint's chart point: where a row meets a column, the meet of the two lines they hold fixed, and elsewhere the image's value there. An image stores the line it holds and its map along it, never its ends". The table's header: "A second place for any of them is a defect." Also `[edges]`.
- `crates/topo/src/pcurves/lift.rs`: `Lift::joint_point`, `Lift::exit_point`, `Lift::corner`, `Lift::window`; `crates/topo/src/pcurves/decision.rs`: `decide_joint`, `singular_at`.
- `crates/mesh/src/chart_table.rs`, module doc "Singular points and the rows they are", `AnalyticRow::is_singular`, `singular_points`; `geom_brep::chart_singularity` (`vertex_at_singular_point`); `topo::chart::Chart::poles`.
- `crates/mesh/src/trimmed.rs`: `face_polygon` (the caller), `singular_vertices`, `on_their_rows`, `one_location_per_branch`, `singular_row_shape`, `CollapsedSides`, `loop_polygon`, `flatten_traversals`.
- `work/charttail/a-joint-replaces-an-images-end-with-no-bound-on-how-far-the-end-stood-off-it.md` and `work/charttail/a-horns-cusp-reads-as-its-upper-apex-so-a-face-below-it-turns-the-wrong-way.md`: filed rows on neighbouring ground (CHARTTAIL owns `crates/topo/src/pcurves/*`). Other readers of a loop's corners, named in `Lift::joint_point`'s doc: `props::quad_lane`, `chart_region`, `spline_trim`, `boolean::spline_known`, `replace_face`, `clearance::boundary_of`.
- `work/tesslane/rectangle-faces-move-to-the-chart-lane.md`: unit 6. It retires the curved lane and makes the chart lane (`trimmed.rs`) the one lane for every face that is not a plane.

## What exists (read on `9cc85e7b822` by the orchestrator, not run)

A chart's singular point is one model point for every `u`: a sphere's poles, a cone's apex, a spindle sheet's apexes (a lemon's two, a horn's one cusp). Whether a loop vertex IS that point is decided at the run's band in one place (`vertex_at_singular_point`, 3-D distance against the band), the decision the loop's lift takes when it turns the face there.

The chart lane builds a face's polygon in the chart from its lift. As of this commit each traversal's ends are `Lift::joint_point(i)` and `Lift::exit_point(i)`: the meet of two held lines where a row meets a column, and otherwise the row's own image evaluated at its end. At a singular vertex where two columns meet (two meridians at a lemon's apex) there is no meet, so the lift answers each image's value at its end.

`trimmed::on_their_rows`, added by unit 6, then moves every polygon point whose vertex is a decided singular point: its `v` becomes the `v` of the nearest singular row, on the point's own periodic copy (`Period::near`). Its doc: the vertex's "chart place is the row's `v`; the stored image of an edge ending there ends where the vertex's own point reads, which a vertex within the band of the pole but off it puts a hair either side of the row." `one_location_per_branch` then keeps one chart location per vertex per branch.

On the base, the curved lane's `loop_polygon` had tie rules of its own at poles; unit 6's item retires it for that reason. What exactly the base did at a singular vertex was not traced for this statement.

## What was measured (by unit 6's reviewers and its implementer; none re-run by the orchestrator)

- With `on_their_rows` removed, on the reviewed head: thin lemons (`revolved_about_y([(0,−1) bulge 0.02, (0,1) bulge 0], Full and Partial(π+0.5))`, also bulge 0.002, every placement and δ tried) refuse `PastPole`, 336 meshes; horns and footballs do not move; the mesh crate's suite stays green at default ε; one step-import row (`poleguard::the_halfcap_eps7_witness_is_band_shaped`) goes red at ε 1e-6 only.
- With only its nearest-copy rule removed (the row's `v` taken without `Period::near`): 288 horn meshes refuse and two sweep football rows go red. Its first draft, without the periodic copy, made a needle refuse `TrimLoopOrientation`.
- On a lemon wedge's spindle face, each pole lies between two column images, `joint_point` falls back to the image's value, and the two chart copies of the pole differ by one ulp in `v` (implementer's print, before `on_their_rows` runs).
- One reviewer's finding, by inspection: `on_their_rows` is a mesh-side rule for a joint's chart point, against the letter of `[one-way.places]`; and, as a style finding, the unit retires `loop_polygon` for its own tie rules at poles and adds a mesh-own tie rule at poles. The implementer, asked whether the rule retires into the lift's joint answer, stopped: it would need the lift to treat a singular point's row as a line a joint can meet, which the clause's two cases do not say.

## What needs deciding

What is the chart point of a loop vertex that is decided to be the chart's singular point, and who says it? Say what the measurements are evidence of: the clause's two cases, the lift's joint answer, what an image holds at a singular point, the band decision and what it is allowed to move, the mesh's polygon, or something beneath them. A vertex within the band of the pole but off it has an image that ends where the vertex reads: what, in the final state, is that vertex's place in the chart, for the mesh and for every other reader of a corner? Does the answer differ between an analytic chart's singular row and a spline chart's collapsed side, between a pole a row arrives at and one two columns meet at, between a periodic `v` (a horn's cusp at π read at −π) and a bounded one?

State the design you recommend as a final state of the code and of the text, say what in the ratified text you would change, and say what is the owner's to decide and what is not a question.
