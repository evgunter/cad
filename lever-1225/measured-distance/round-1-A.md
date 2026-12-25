# Designer A: what a measure between two parts means when they are not quite parallel

## Recommendation (likely)

**A measure of two operands reads the second from the first's carrier, over the second, and only there.** `gap(outer, inner)` and `distance(a, b)` each say: "the second face stands this far off the first face's plane (or axis line), the same to within ε at every point of the second face." Three rules follow.

1. **The first operand is the datum, the second is what is read.** The first enters only as its carrier (an exact plane or line). The tilt is levered over the second face alone: its far distance `R` from the place in rule 2. One number exists where `sin θ · R` is decided Zero.
2. **The number is the second face's mean offset**, which is the offset at the face's area centroid, because the offset is affine across the face. The centroid is a function of the face as a set of points: not of its corners, seams, cover or where it was drawn.
3. **Two axes that are not parallel have a distance only where their closest approach lies at the parts**: both feet of the common perpendicular inside the ball that holds both faces. Otherwise the measure refuses with "neither parallel over the second pin nor passing each other at the parts". A cylinder face in `distance` is read as the axis pose of its carrier, so faces and the axes read off them give one answer.

The reason: the brief's five defects are one defect. The number is being read somewhere other than where the statement is about. Main reads at stored origins, PR 11261 at a ball of both faces about a corner mean, and the axis arm 10 km away. Ev's ruling on PR 7141 (a lever is read from the geometry its verdict is used over) applies to the value too.

## Premise check

- **"Where should the centre be" is the symptom; the missing concept is what is read from what.** `gap` is already defined as "the inner's offset from the outer along the outer's outward normal" (`measure.rs` header, C5). Taken at its word, the outer face's extent never enters. E3's "extent of both operands together", and PR 11261's `over_both`, lever a statement nobody makes: that the two carriers stay one distance apart everywhere between two faces that may be metres apart.
- **The place's derivative is not needed; only its position is.** For `m(p) = f(c(p); p)`, `dm/dp = ∂f/∂p` at fixed `c` plus `∇f · c'(p)`, and `|∇f|` is the tilt, at most ε/R once parallel is decided. So "the cover's centre has no derivative at a dual scalar" is not the obstacle. A place may be lifted as a constant, with error at most `θ·|c'|`. The real fault of the cover's centre and of the corner mean is that their *position* depends on how the face was made, and position enters the lean sensitivity at first order. (sure)
- **A face-to-face measure cannot carry a toleranced lean.** Over a box where the lean exceeds ε/R the parallel verdict flips and the leaf is refused mass (E6). So the lean sensitivity is local by nature (E4). An author who tolerances a lean should measure a point from a face, which needs no parallelism. This is worth a sentence in E4.
- **Existing precedent:** `line_off_plane` and `line_offset` already do exactly this for a line edge against a plane pose: both ends' offsets within the band, read at the edge's midpoint.
- **Brief item 4 (radius against diameter):** with the arm as the far distance from the place, every point of the read face is within ε of the number, and two points may differ by 2ε. That is what an assertion needs, since it compares the number. E3's text should say so.

## The design as a final state

**Planes** (`gap`, `distance`): the value is `planes_apart(first, second, at = centroid of the second face)`. The arm is the second face's far distance from that centroid, an upper bound from its cover. A loose cover refuses sooner; it never changes a number that is read.

**Round faces:** the same rule. For a plane and a cylinder, or two cylinders, the reading varies only along the axis, so the place is the second face's centroid projected on the axis. The arm is the second face's extent along the direction the reading varies in. For two axes that is the axial window, not the lateral distance between them. Spheres need no place.

**Two axes, three outcomes:**
- parallel over the second's window: their separation, read at that place;
- closest approach inside the ball of both faces: the common perpendicular's length (crossing bores read 0; a worm and wheel read their centre distance);
- otherwise: refused. The lines-only reading is discontinuous at coplanar-parallel, so the band between is where no number is true of the parts.

**What the derivative means to a stackup reader:** the rate at which the second face's mean offset from the datum plane changes. A lean of the second face about its own centroid contributes 0. A lean of the datum about a pivot contributes the distance from the pivot to the second face's centroid. It is exact up to the tilt the verdict let through.

**The parallel test at each scalar:**
- `f64`: `Margin::levered(sin θ, R)` decided Zero gives the number; decided nonzero is typed `NotParallel`; in band it escalates. No floor and no rounding bound (PR 8299 is kept).
- `Interval` over a box: Zero has to hold at the upper ends of sine and arm, so every member is parallel over the read face. The place is an enclosure and adds `θ · width`.
- Dual: the decision reads the value channel alone (E4). The place's derivative is carried where the centroid is closed form, and is otherwise a constant.

**No new record flows to a reader.** The measure's output stays one length, and a refusal carries the decision's margin as today.

**The refusal's words:** "the second face is not at one distance from the first's plane: it varies by about `sin θ · 2R` across it". Where the swapped order reads, the recourse names the swap; otherwise it names a point-to-face measure or a clearance.

**What it leaves possible that some will dislike:** see "least comfortable" below.

## Worked cases

Checked with ε = 1e-9 and K = 10, by `/tmp/claude-0/s/270476446790/scratchpad/measured/A/n.py`.

| Case | Main / PR 11261 | Recommended |
|---|---|---|
| 10 mm cap over the 3-4-5 wall, 4.1e-8 rad | main refuses everywhere; PR reads | reads wherever drawn (R = 7.1 mm, margin 2.9e-10) |
| 100 mm disc over a square plate, turned or extruded | PR: 0 extruded, −25 mm/rad turned; arm 50 or 75 mm | centroid is the centre both ways: 0 mm/rad for a lean about its middle, one verdict, Zero up to 2e-8 rad |
| 0.1 mm chamfer on a 100 mm plate | PR: sensitivity moves 4.99 mm/rad | centroid moves 3.5e-8 m |
| Turned 100 mm flange over a 1 mm plate, lean 8 to 14 ε per metre | PR undecided from about 1.3e-8 rad | reads either order; `gap(flange, plate)` reads to 1.4e-6 rad, `gap(plate, flange)` to 2e-8 rad |
| Two 2 mm pins 10 mm apart, one leaning 1e-6 rad | axes read 0 (they meet 10 km off); faces refuse | faces and axes both refuse: not parallel over the pin, closest approach 10 km outside the ball. Neither "≤ 1 mm" nor "≥ 9 mm" gets a verdict |
| Two pins that cross | axes 0; faces refuse | `distance` reads 0, or their skew offset, from faces or axes alike. `gap` still refuses: no closed form for skew material |
| 5 mm boss at the end of a 2 m beam, carriers 4.1e-8 rad apart | PR refuses (1 m arm, 4.1e-8 m) | `gap(beam top, boss top)` reads (R = 3.5 mm). Sensitivity is 0 to the boss's lean about itself and 2 m/rad to the beam's lean about its far end. `gap(boss, beam)` refuses, truly: the beam's top is not at one height over the boss's plane |

On the boss case, PR 11261 with any centre fix would still read at or near the beam's middle and report about 1 m/rad for the boss leaning about its own middle.

**Least comfortable (mine): two 5 mm pads 2 m apart, carriers 4.1e-8 rad apart.** Both role orders read, and they differ by `θ · 2 m` = 82 nm, which is 82 ε. So `gap(A, B) = c` can hold where `gap(B, A) = c` is violated. Each is true as stated (B's height over A's plane; A's under B's), and metrology would also demand a datum. But `distance` looks symmetric and is not. The symmetric reading (alternative B) refuses both orders instead.

**Second discomfort:** a V of two pins, or tripod legs, whose axes meet just outside the ball is refused though the lines do meet. The author then states it as a point on each axis.

## Alternatives, and why each lost

- **B. Symmetric, levered over the hull of both faces** (E3 as written; PR 11261 with its centre made a function of the sets, such as the midpoint of the two centroids). It means "the two planes are one distance apart anywhere on or between the faces". It is coherent, and it is the only reading under which `distance(a, b) = distance(b, a)` to within ε. It lost for three reasons:
  - it refuses the boss on the beam, and bolt holes 2 m apart;
  - its place lies off both parts, which gives a 0.5 to 1 m/rad sensitivity for a boss leaning about itself;
  - it prices tilt over geometry that the statement is not about.
  If Ev wants `distance` symmetric, the split is `gap` by datum and `distance` by hull. That costs two meanings over one pair, and `gap` reading where `distance` refuses. Tightening from the recommendation to B later is easy.
- **C. The extremum over the faces (least gap).** It depends only on the sets, but it has a kink at exactly parallel, so the nominal has no derivative. It is also `clearance`, which E3 already makes a requirement decided without computing the minimum.
- **D. Report a range or a band.** The output stops being a length, and E2 says a band has no measure. Every definition over it would need new arithmetic.
- **E. Main.** The value depends on where the sketch was drawn.
- **F. Axes as segment-to-segment distance.** It is continuous and gives the leaning pins about 10 mm. But it is a minimum again: it has a kink at parallel, and it adds interior-or-end decisions at every scalar. Nothing needs it that a point-to-axis distance or a clearance does not say. (unsure; it is the best rival for the axes)
- **G. Axes as whole lines (today).** It reads 0 for the leaning pins.
- **H. Refuse every non-parallel axis pair.** It loses "two axes meeting" (CHECKS' row) and a worm's centre distance.

## Ratified text

**Provenance.** E3's lever paragraph was written by an agent in revision E12 (commit `5b17b062e6a`, 2026-09-03) and ratified on PR 1712, whose subject was parameter-aware certification. I found no words of Ev's on the lever; the PR's comments returned nothing to me.

- **ERROR-DESIGN E3 disagrees with itself.** "Parallel to within ε across the faces it is used over" against "`L` an upper bound on the extent of both operands together": the gap is used over the read face only. Replace the paragraph with:
  > **A measure of two faces reads the second from the first's carrier, over the second.** It reports one number only where the second face's offset from that carrier is the same at every point of it to within ε. So a tilt's margin is `sin θ · R`, with `R` the second face's far distance from where the number is read, and no floor. The number is the face's mean offset, read at its centroid, which the face's points alone fix. *Today's means:* an upper bound on `R` from the face's cover, which errs towards refusing. The separation is the wrong lever, since at separation 0 two crossing planes would pass, and a fixed length would be an arbitrary constant. Two axes not parallel over the second face have a distance only where their closest approach lies in the ball that holds both faces.
- **E4:** add that a lean sensitivity of a face-to-face measure is of the mean offset, and holds only while the faces stay parallel to within ε.
- **CHECKS.md, table row 2:** "`Distance` between the poses the carriers have: two axes read parallel over the second's face (one line), or passing each other inside the ball that holds both faces (meeting)". Under "the recourse is the rule read backwards", add that the minted assertion takes the role order that reads.
- **DESIGN `[assertions.quiet]`:** kept. Add to the second bullet: "A `Gap` reads its second cell from its first's carrier, so over two unequal faces the order that reads is the one that reads the smaller."
- **`crates/geom-core/README.md`, "The consumed extent":** "any point is sound provided the datum and its lever are read at the same one" is true of a verdict and false of a reported number. Add: "A number that is reported is read at a point that the region alone fixes, its centroid, because the point enters the number's derivative at first order. A verdict may read at any."

## What the orchestrator needs

- **Not checked:** where the wall's 4.1e-8 rad comes from. Composing the fixture's spins at `f64` should leave about 1e-16. If kernel turns do lose half their digits, then under every option a face over about 24 mm on a slope leaves Zero, and over about 244 mm is refused. That would be a defect one level down, worth its own row. I could not build to find out.
- **Assumed:** a face centroid at generic `T` is within reach (`geom-brep` `props` already integrates area). Where it is not closed form, the constant-place argument lets an `f64` quadrature serve.
- **Off the question:**
  - The reviewer's probe shows `planes_apart`'s interval width growing with the stored origin's distance. That survives this design and belongs under `work/lever`.
  - A cover's looseness can still differ between a turned and an extruded face. That moves the refusal threshold, never the number.
- **Glimpsed:** the title of the forbidden tally file, in a diffstat; and a commit subject naming a fork-log row. Neither was opened.
- **From memory:** nothing was used. The one indexed note concerns merge approval.
