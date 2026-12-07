## For Ev

**Recommendation (likely).** The point is fixed at the joint, not in the mesh. When the loop walk decides a joint is on the chart's singular set, it is deciding which line the chain runs along there: a sphere's pole row, a cone's apex row, the sheet apex row on the copy it chose, or a spline net's collapsed side. That line should be stored with the joint's element and read by the lift. Each image's end at that joint is then the image meeting that line, the same way a row meets a column now. The point is set once, by the joint decision, and every reader of a corner gets the same answer. `trimmed::on_their_rows`, its nearest-copy rule and the mesh's second incidence check (`singular_vertices`) go away. `[one-way.places]` gets a third case instead of a mesh-side exception.

Terms used below:
- *Singular line*: the coordinate line a chart's singular point fills in the chart. A sphere pole is the row `v = ±π/2`, a cone apex is `v = 0`, and a sheet apex is `v = ±v*`. A spline collapsed side is the knot-domain end its fixed axis holds.
- *Joint*: where the loop's chain passes from one edge's image to the next.

### Premise check (§1)
- **The brief's premise holds (sure): the snap is a real need.** The base did the same thing in the mesh. The curved lane's `walk::loop_polygon` (at `a567e859fd`) gave every pole entry `v = vp` exactly and chose a horn's copy with `vp.copysign(v of the leaving meridian)`. Unit 6 ported that rule into `on_their_rows`; it did not invent it. The measurements show it is needed: without it, 336 lemon meshes refuse.
- **What it points to (sure):** the joint decision is made and then thrown away. `decide_joint` classifies the joint and picks the copy, but stores only a `JointElement(Deck)`:
  - `singular_at` decides *on the pole/apex* or *on these sides*.
  - `apex_side` decides which copy of a horn's cusp row the ends are at, and refuses `CuspCrossed` when the two ends disagree.
  - `side_walked` decides whether the joint walks *along* one collapsed side or turns a *corner* of two.
  
  `Lift` has no field for any of this. The mesh says as much in `face_polygon`'s doc: "The lift does not store that decision … so the mesh reads the incidence again". So the mesh decides it again, at the run's band rather than the mint's, and then reconstructs from numbers what the joint had already decided:
  - which line: the nearest row;
  - which copy: `Period::near`.
- **What each measurement shows** (re-read by inspection, none re-run):
  - The 336 lemon `PastPole` refusals and the one-ulp `v` gap between two meridians at a lemon's apex both come from the same thing. At a joint the clause does not cover, `joint_point` falls back to the image's own end, and that end is a band's width off the line.
  - The 288 horn refusals (without the nearest-copy rule) and the needle's `TrimLoopOrientation` happen because the mesh re-derives the copy that `apex_side` already decided.
  - The red result at ε 1e-6 (`the_halfcap_eps7_witness_is_band_shaped`) fits incidence being decided at two bands. *Unsure*: I did not read that test.
- **This is not a mesh question, nor a question about what an image stores (sure).** The image is right as it stands. A meridian whose vertex lies within the band but off the pole reaches the true pole at a slightly different carrier parameter. Its value at the vertex's parameter, `v_s − δ`, is the curve's honest value there. Forcing the image to end on the line would store an end, which `[one-way.places]` rules out ("never its ends"), and would make the image describe a different curve than its carrier. The vertex's chart point comes from the joint decision. The first case of the clause already works this way: there the chart point is the meet of two held lines, and neither image's end is read.
- **The implementer's stopping point was the answer (sure).** "The lift would need to treat a singular point's row as a line a joint can meet." Yes, it should. The second-case fallback, "elsewhere the image's value there", is the gap.

### Ratified text I would change (§2)
`[one-way.places]`, the row "A loop's position in its face's chart", written by `0af698df45c` (the IsoLine fork). The two cases are the right rule wherever a joint is off the singular set. The text never mentions singular joints; I read that as an oversight, not a ruling. I could not read the PR thread to confirm whether Ev wrote the wording or approved agent text. The change:

> every joint's chart point: where a row meets a column, the meet of the two lines they hold fixed; **at a joint on the chart's singular set, the meet of each image with the singular line the joint decision walks there (the arriving image's exit and the leaving image's entry: the line's value in the channel it holds, the image's held value or its own value in the other)**; and elsewhere the image's value there.

The topo README's matching row says the same thing and changes with it; it already says the boundary passes "through a pole or an apex along the face's turn there". The mesh's `chart_table` module doc ("decided once") and `face_polygon` doc also change, but they are not ratified text.

### The answers, each as a final state
**A. Joint-owned singular line (recommended).**
- *What changes:*
  - The stored joint record gets one more piece of data next to its deck, the singular line it walks:
    - none;
    - one line, carrying the value on the stored copy;
    - or, for a spline corner, two lines.
  - `decide_joint` produces it, and the door stores it with the element.
  - `Lift::read` reads it with no band, and `Lift::decided` carries it.
  - `joint_point` and `exit_point` answer the meet with that line. `corner`/`stored_corners` gain the matching case.
  - The lift moves the line's value onto the image's branch by the image's deck, as `stored_corners` already does with `Period::moved`.
- *What it makes true:*
  - One decision, at one band, for every reader: the mesh, `chart_region`, `quad_lane`, `spline_trim`, `boolean::spline_known`, `replace_face` and `clearance::boundary_of`.
  - The two chart copies of a pole lie on the line bit for bit.
  - The mesh can no longer disagree with the lift.
- *What it removes:* `on_their_rows`, `singular_vertices` (the mesh reads the singular joints off the lift), `CollapsedSides::holds`/`points`' incidence check, and the `Period::near` copy rule.
- *What it leaves possible:* an image's end may stand off the line it is replaced by, with no stated bound. That is the existing open CHARTTAIL row "a joint replaces an image's end with no bound", and singular joints join it.
- *Cost:* the joint record is a stored type, so every door that writes a joint must write the line too. That is a property of the final state, and the right one: the mint already says "decide, then store".
- *Reversibility:* reversible. It adds data and does not change a contract.

**B. The lift decides the line again on read.** `Lift::read` would take a band and call `singular_at` again. This breaks the ratified "`Lift::read` … no band", and every reader still decides at its own band. Rejected.

**C. Status quo: a mesh rule, with the clause amended to allow it.** This creates a second home for a joint's chart point. The other corner readers keep the image's end at a singular joint, a band's width off the line. The copy is chosen by nearness rather than by the joint's decision. Rejected; it is exactly the tie-rule pattern unit 6 retired `loop_polygon` for.

**D. Images stated to end on the line** (extending `PoleEnd`/`SingularEnds` from sphere conics to every image). This stores an end, which the clause forbids, and makes the image describe a different curve than its carrier. Rejected.

### The cases the brief asks about (all likely)
- **A vertex within the band of the pole but off it.** Its chart place, for every reader, is on the singular line. Its 3-D position stays its own. The mesh's corner there reads the surface at the line, which is the pole, within the band of the vertex. That is no worse than the base or the current head.
- **Two columns meeting at the pole vs. a row arriving.** One rule covers both. A row image that holds the singular line already meets a column under the first case. Two columns, or a conic arriving obliquely, meet the singular line under the new case, taking the image's own `u` where it holds no column. Worked example, a lemon wedge's apex:
  - two meridians, `u = 0` arriving and `u = θ` leaving;
  - chart points `(0, v*)` and `(θ, v*)`, both exact;
  - the polygon side between them is the line itself.
- **Analytic row vs. spline side.** The rule is the same; only where the line's value comes from differs (the chart's singular points vs. the knot-domain end). A spline corner (`SideWalk::Corner(a, b)`): the arriving image meets `a`, the leaving image meets `b`, and the chain passes through the corner where `a` and `b` meet. The mesh then walks that corner instead of keeping "two copies and no point between", which it does today and which is filed under `work/tesslane/`.
- **Periodic vs. bounded `v`.** On a horn the copy is the one `apex_side` decided (`+v*` or `−v*`), carried onto the image's branch by its deck. It is never the nearest copy. A bounded `v` has one value. The rule does not change.

### Yours to decide, and what is not a question
- **Yours:** the clause change above. Optionally, whether the joint record or a separate stored row carries the line; I lean to the joint record, because it comes from the same decision.
- **Not a question:**
  - that the snap is needed (it is measured);
  - which copy to use (`apex_side` already decides it);
  - deleting `on_their_rows` once A lands.

## For the orchestrator
- **Assumptions:**
  - The mesh's "run's band" can differ from the band a body's joints were minted at. I did not trace the mesh's band source.
  - The singular joints that are stored are exactly the ones `AzimuthRule::OnSingularSet` / `OnCollapsedSides` classifies, plus `Collapsed` (a whole spline net under the band). That last one has no line; I left it with none.
- **Not checked:**
  - what `poleguard::the_halfcap_eps7_witness_is_band_shaped` asserts;
  - whether the other corner readers (`clearance::boundary_of`, `chart_region`) are wrong today at singular joints. They read the image's end there, so they disagree with the mesh by up to a band, but nothing I read shows it failing.
- **Possible over-reach in A to weigh:** `decision::singular_ends`/`on_a_pole` (sphere conic images) decides pole incidence again per edge, "where the loop walk decides". With the line stored on the joint, an at-rest read could take it from the joints at the edge's two ends. The mint still has to decide it before it stores anything, so this is a follow-on, not part of the fork.
- **Ownership:** A touches `crates/topo/src/pcurves/*` and `joint.rs` (CHARTTAIL's ground) as well as the mesh. Unit 6 cannot land it alone. A sensible sequence: unit 6 merges with `on_their_rows`, and a row is filed now against CHARTTAIL to retire it, citing this report and `face_polygon`'s own doc admitting the second decision.
- **Off-question finding:** the mesh's spline-side walk refuses to walk a vertex that is on two sides, while `side_walked` in topo decides `Corner`. This is a known filed row; A resolves it.
- **Brief accuracy:** I found no errors. The base's rule lives in `walk.rs` (`jpole`/`vp`), not `curved.rs`; `curved.rs` only calls `loop_polygon`.
