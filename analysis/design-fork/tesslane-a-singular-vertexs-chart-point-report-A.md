## For Ev

**Recommendation.** A loop vertex decided to be the chart's singular point has no single chart point. Its place is the singular **line** (a pole's row `v = v_s`; a spline net's collapsed side), and the loop has a **side** along that line there, from the arriving image's place on it to the leaving image's. The joint holds that line the way an image holds its own, and the lift says so: which line a joint walks is part of the one joint decision (`decide_joint`), recorded with the joint's element and answered by `Lift`. Each end's corner is then a meet of two held lines, like any other corner. `trimmed::on_their_rows` goes, with the mesh's own re-read of the incidence and a parallel rule in props. Confidence: likely.

Terms: an *image* is an edge's curve in its face's chart; its *held line* is the coordinate line (`u = c` or `v = c`) it lies on; a *joint* is where two consecutive images of a loop meet at a vertex; its *element* is the whole number of periods (a "deck" move) the joint shifts the next image by; the *lift* is the chain of images so shifted; the *band* is the run's tolerance width a decision is taken at.

**Premise check.**
1. The gap is in the clause and the code, not in the lift's stated meaning. `topo::joint`'s module doc ("The singular set") and `Lift`'s type doc already say a joint on the singular set "is a side of the face's region in the chart" and that the boundary "runs along [the singular latitude] from the arriving image's exit to the leaving image's entry". Nothing represents that side, and the sentence contradicts itself: those exits are not on the latitude. (sure)
2. "Decided in one place" is one predicate (`vertex_at_singular_point`) called at several sites, and the lift's decision is richer than it. `decide_joint` also decides *which* line: a horn's cusp is one point on two rows (`v = ±π`), sided by `apex_side` at a margin of `r·v*`; a net vertex can be on two collapsed sides, and `side_walked` decides whether the joint walks one or goes round the chart's corner along both. It uses the answer to pick its azimuth rule and stores only the element. (sure)
3. The mesh is not the only second place. `props::quad_lane` (`trim_rectangle`, `joint_defect`) infers a collapsed-side walk from "two consecutive columns at different values" and measures each end "against its own corner of that side": `on_their_rows`' rule again. The retired curved lane gave a pole entry "the chart's pole v" as well. The singular lines' values are spelled four times: `Chart::poles`, `trimmed::CollapsedSide.held`, quad_lane's `collapsed` list, `side_walked`. (sure)

**What the measurements are evidence of.** A decision that is taken, used and thrown away, so each reader rebuilds it from rounding-level data. An image stores a line and a map; its end is the map at the edge's span end, which is the chart reading of the vertex's *own* point along that edge. The vertex is within the band of the pole, not on it, so each image ends a different hair off the row, on either side. On a thin lemon the hair exceeds the four ulps `passed_by` allows (the 336 `PastPole`s), and two images give two hairs (the one-ulp print). The 288 horn refusals and the needle's `TrimLoopOrientation` are what it costs to re-derive "which copy of the row" from float values when the joint had already decided it with a margin. It is not evidence about the mesh's polygon, the band, or what an image holds.

**The final state.**
- *The singular lines have one home*, beside `geom_brep::chart_singularity::singular_points`: each `Singularity` with the chart line it is (axis and value: `±π/2`, `0`, `±v*`, a net's domain end), for every scalar. The four spellings above read it.
- *The joint decision returns what the chain does at the joint*: the images meet; or it walks one singular line (named by its `Singularity`); or two, round a net's corner. A label, never a number. It is stored with the element, so `Lift::read` has it with no band, `Lift::decided` has it from the same call, and tier 3 re-decides it with the element.
- *The lift answers.* The line in the lift's frame is the chart's line carried by the row's own deck: integer arithmetic, so a horn's `−π` and a sphere's twin sheet need no nearest-copy rule. `joint_point`, `exit_point` and `stored_corners` read it as a held line. Where the image holds the crossing axis the corner is the meet, exact. Where it holds none (a small circle through a pole) it is the image's value with the line's coordinate set to the line's value. `window` and the hulls include the side.
- *Readers.* The mesh keeps reading its traversal ends from the lift and takes the side from it too; `singular_vertices`, `AnalyticRow::is_singular`, `CollapsedSides::holds` and `on_their_rows` go, the collapsed-side walk follows what the lift names (including the two-sides corner, today a filed coarse shape), and `passed_by` is left reading interior points, its real job. Props reads the side instead of inferring it.
- *Left possible:* a door writing a label the decision would not give. Loud at tier 3, as a wrong element is today.

**What the band decision may move.** No 3-D point and no image. It fixes the joint's two corners on the line, each off its image's end by at most (the band's zero width + 2ε) over the chart's stretch, in the line's held coordinate only: the vertex is within the band of the point (the decision), the carrier's end within ε of the vertex (edge certificate), the image within ε of the carrier (row envelope). So at these joints the replacement of an image's end is bounded by the decision that licenses it, which the open CHARTTAIL row on unbounded replacement does not have elsewhere. (likely; chained by reading, not run)

**Does the answer differ?**
- Analytic row or spline collapsed side: no. A net's side can hold `u`, so rows arrive at it, and a corner has two; the rule is stated by line.
- A row or a general image arriving, or two columns meeting: no. One rule, with the meet where there is one.
- Periodic or bounded `v`: no. Which copy is the joint's stored label plus the row's deck.

**Worked example.** A lemon wedge's face: meridian at `u = 0` up, the north apex, meridian at `u = θ` down, the south apex. Today `exit_point(0) = (0, v* + h₀)` and `joint_point(1) = (θ, v* + h₁)`, the two `h` unequal, and the mesh sets both to `v*`. In the final state the joint records "walks `SheetApexUp`", the lift answers `(0, v*)` and `(θ, v*)` as meets, and the side between them is the lift's. A horn's lower needle records `SheetApexDown` at its cusp, so its line is `v = −π` by the decision.

**Ratified text to change.** `[one-way.places]`, the row "A loop's position in its face's chart", gains the third case. Suggested: "…and every joint's chart point: where two held lines cross, their meet (two images' lines, or an image's and the singular line a joint on the chart's singular set holds), and elsewhere the image's value there, set onto the joint's line where it holds one. A joint on the singular set is a side of the loop along that line. An image stores…". Provenance: commit `0af698df45c` (2026-11-15, "the IsoLine representation, weighed (fork 271)"), a fork about iso images and rectangle corners. I did not read its PR thread, so I cannot say whose words they are; the fork's subject suggests singular joints were not weighed, not ruled out. The code docs named in premise 1 and `chart_table`'s "Singular points and the rows they are" change with it; they are not ratified.

**Yours to decide.**
1. *Stored or re-decided.* The alternative stores nothing: `Lift::read` takes the run's band and decides the side again (`singular_at`, `apex_side`, `side_walked`).
   - For: nothing new is stored and no door carries a label; incidence on a singular point is already re-read by the one predicate at rest and on import.
   - Against: a read with no band becomes one with a band that can refuse; and the element stays stored while the side does not, though they are one decision. An element decided as a turn means nothing beside a re-read that says "off".
   - Lean: stored (likely). Reversible either way, since readers see only the lift's answer.
2. The clause's wording.

**Not a question.** A mesh-side rule for a joint's chart point is a second place (the table's header; unit 6's own item says a loop's place is "stated once"). The image does not change. The vertex's 3-D point does not move. Loosening `passed_by` to a band instead would be a second threshold for the same incidence and would still leave props needing the exact line.

## For the orchestrator

**Sequencing (not a design question).** The final state changes `topo::pcurves` (CHARTTAIL's ground), `topo::joint`'s stored element, `geom_brep::chart_singularity` and `props::quad_lane`. Unit 6 cannot land it inside its lane. Either unit 6 lands with `on_their_rows` and a filed CHARTTAIL row naming it as the rule the lift will own, or it waits; I did not weigh that.

**Errors and gaps in the brief.**
- "Decided in one place": one predicate, several sites, and the lift's decision also sides the horn's cusp and picks collapsed sides (premise 2).
- "What the base did was not traced": `a567e859fd:crates/mesh/src/curved.rs`, the doc on its trim-box guard, says "the walk gives it the CHART's pole v (`Chart::poles`)". The base placed a pole entry on the row by a rule of its own too.
- The brief does not mention props' parallel rule, which is the stronger evidence that the home is the lift.

**Not checked.**
- Nothing was run; every measurement is taken from the brief.
- The (band + 2ε)/stretch bound is chained from doc comments (`decide_joint`'s "joint's 3-D coincidence" paragraph), not derived from the code.
- That a kill's bridged joint composes two elements at one vertex, so a label composes with them, is read from `topo::joint` "Kills are sums" and `Body::bridged_joint`'s doc; I did not trace `euler_kill`. If a door composes across vertices, it must re-decide the label there.
- Whether the stored element is persisted, which would make the label a format change.
- `Singular::Collapsed` (a net whose whole `u` domain is under the band) and the cone's `apex_nappe` were not traced; I assumed the cone's line is `v = 0` on either nappe.
- I assumed the mesh's band equals the mint's, same run and same ε. If they can differ, today's mesh can read "off" at a joint stored as a turn; the stored label removes that.
- Whether any reader trips on `Lift::window` ending a hair past a pole's row (the hull of the images' span boxes).
- Spline polygons: `on_their_rows` runs on analytic charts only, so a spline face's two copies at a collapsed side keep their images' own values while `SidePoints` puts the walked points exactly on the side. I did not check whether the copies are bitwise on it.

**Defects off the question (not filed; read-only lane).**
- `props::quad_lane::trim_rectangle` and `joint_defect`: a second spelling of a singular joint's corners, inferred from a step between two lines of one axis. Belongs to CHARTTAIL, or to the row this fork files.
- `boolean::spline_known::corners` matches `joint_point` / `exit_point` against the knot domain's ends exactly. At a collapsed side between two columns the lift answers the image's value, so that corner is found only when the image's end is bitwise the domain end. It is conservative and probably misses corners; unsure, read from a fragment.
- `topo::chart::Chart::poles` is `f64`-only and holds the singular rows' `v`; the home `chart_singularity::singular_points` has the points but not their lines.
- The filed row `a-spline-vertex-on-two-collapsed-sides-keeps-its-polygons-copies-unwalked` closes structurally under the recommendation, since the lift would name both sides.
- The open CHARTTAIL row `a-joint-replaces-an-images-end-with-no-bound-…` gets a bound at singular joints only; ordinary corners stay as filed.
