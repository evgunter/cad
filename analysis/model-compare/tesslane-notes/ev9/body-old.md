**Two things to decide, both in `docs/DESIGN.md` `[one-way.places]`, the row "A loop's position in its face's chart". Two designers weighed it over three rounds and agree on both; they differ by one clause of wording.**

**1. A third case for a joint's chart point: a joint that walks a singular line of the chart holds that line.**

A loop vertex at a sphere's pole, a cone's apex, a spindle's apex or a collapsed side of a spline net is one point of the model and a whole line of the chart. The row gives a joint's chart point two cases: where a row meets a column, the meet of the lines they hold; elsewhere, the image's own value there. Where two meridians meet at a pole there is no row to meet, so each image's own end is read. The vertex is within tolerance of the pole, not on it, so that end is a hair off the pole's row, and a different hair for each image.

The loop walk already decides which line the chain runs along at such a joint (and, at a horn's cusp, which copy of the row), uses it, and stores only the joint's whole number of periods. So each reader rebuilds the line from rounded values:
- the mesh moves those points onto the nearest singular row (`trimmed::on_their_rows` in unit 6, PR 8613; the lane it retires did the same in its own words);
- the volume certificate's `props::quad_lane` infers a walk along a collapsed side from two columns in a row.

*Measured by unit 6's reviewers:* with the mesh's rule off, 336 thin-lemon meshes refuse; with only its nearest-copy choice off, 288 horn meshes refuse.

*Proposed:* the joint decision keeps which singular line it walks, as a label stored with the joint's element (none; a pole, an apex, or a sheet apex on the side decided; a collapsed side; two sides round a net's corner). The lift answers each end's corner there as the meet with that line, and the joint is a side of the loop along it. No image and no 3-D vertex moves. The mesh's and props' own rules go, and the singular lines' values get one home.

*Rejected:* keeping the mesh's rule and amending the clause to allow it (a second place, and every other reader of a corner still reads the image's end); stating that images end on the line (it stores an end, which this row forbids, and makes the image a different curve from its carrier).

**2. The label is stored, not decided again when the lift is read.**

Both designers read this as already settled by the row ("read from the stored rows or decided at a band, as the caller names") and by topo's README (`Lift::read` takes no band; "neither falls back to the other"). I am putting it to you anyway, for two reasons:
- those sentences were written in PR 6900 (merged 2026-11-13), which was not an `[ev]` PR and carries no comment of yours;
- it changes EMBED's parked half of the joint reading you approved on PR 7991. Its unmerged `Lift::joints` (branch `embed/joint-lift`) gives each joint one record (its point, both images' own values, what kind of joint it is) and decides again, at the reader's band, whether the joint is on the singular set. Under this answer that method keeps its record and loses its band: it reads the stored label. Both designers, reading it, found it already differs from the decision it repeats: it calls two kinds of joint singular that the walk decided as ordinary.

*The alternative:* store nothing new, and have `Lift::read` take a band and decide again. For it: no door has a label to carry. Against it: a read that can refuse; the joint's element stays stored while the line it walks does not, though they are one decision; and a reader's band need not be the one the body was built at.

**The wording.** The diff's sentence is "A joint that walks a singular line of the chart (two, round a net's corner) holds it, recorded with its element, and is a side of the loop along it: each image's corner there is on that line, at the image's own coordinate along it."
- Both designers wrote "each image ends on that line". I wrote "each image's corner there is on that line" so it cannot be read against the row's "never its ends". Say if you prefer theirs.
- Designer B would add "and the image's own value there stays readable beside that end"; designer A leaves that to the code's doc, since the row's last sentence already says what an image stores.

**Not yours:**
- Who builds it. It is filed as a unit on CHARTTAIL, whose ground the lift is, with EMBED's branch named as coupled work: `work/charttail/a-joint-on-the-singular-set-holds-the-line-it-walks.md`.
- Unit 6. It merges with the mesh's rule in place, pinned by rows, and `work/tesslane/a-singular-vertexs-chart-point-is-moved-by-the-mesh.md` waits on the unit above.
- A neighbouring question that is not this one: a joint between a line an image holds and an image that holds no line (a section curve). Unit 6 measured it and filed it on its own row, `work/charttail/a-joint-between-a-held-line-and-an-image-on-no-line-reads-the-images-end.md` (in PR 8613, not on main yet). Nothing you answer here decides it.

The evidence and the three rounds are in those two rows and in `work/tesslane/log.md` (the 2026-12-07 entry on the singular vertex); the rows and the log entry are in PR 8698, merged, so the other tracks see them now. Nothing in this PR merges until you answer.

<details><summary>Designer A, for Ev, as written (first report, then what each round changed)</summary>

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

**After round 1 (shown B's report):**

**For Ev unchanged except:**
- Under "The final state", second bullet, replace "A label, never a number. It is stored with the element, so …" with: "A label, never a number: the joint's element stays the integer half of the row, and the line's value is read from the one home. It is stored with the element, so `Lift::read` has it with no band, `Lift::decided` has it from the same call, and tier 3 re-decides it with the element. The element is not persisted, so no format changes."
- Replace "Yours to decide" item 1 (the whole "Stored or re-decided" item) with: "Not a question unless you reopen it: the same row already says the joint decision is 'read from the stored rows or decided at a band, as the caller names', and topo's README that `Lift::read` takes no band and 'neither falls back to the other' (both from commit `ccd4828d6d4`, 2026-11-12, agent-written; I could not check your sign-off). Re-deciding the side at read would be that fallback, and it would let the stored element and the re-decided side, one decision, disagree."
- "Yours to decide" is then one item: the clause's wording. Replace the suggested wording under "Ratified text to change" with the sentence in 6.
- In "Premise check" 3, replace "The retired curved lane gave a pole entry 'the chart's pole v' as well." with: "The retired walk (`walk::loop_polygon`) set a pole entry to the chart's pole `v` and chose a horn's copy by the sign of the leaving meridian's `v`, the rule `apex_side` now decides in the lift."
- Add to "The final state", after the first bullet's last sentence: "This home and props' rule are part of the final state, not follow-ons."

**After round 2 (shown EMBED's unmerged branch):**

Unchanged except two replacements. The clause wording I would sign stands as in round 1.

- Replace the round-1 "Not a question unless you reopen it: …" item with:
  "**Stored, or decided again at read.** The same row says the joint decision is 'read from the stored rows or decided at a band, as the caller names', and topo's README that `Lift::read` takes no band and 'neither falls back to the other'. I read that as settling it for stored. One parked branch reads it the other way: EMBED's `embed/joint-lift` (`Lift::joints`), the lift's half of the certificate work you approved on PR 7991, decides each joint's incidence again at the reader's band on a lift read from stored rows. Under this recommendation that method keeps its record and loses its band: it reads the stored label. The reason beyond the text is that the element and the side are one decision, and that branch's own item notes a reader's band 'need not be the mint's'."
- Add to "The final state", third bullet: "The lift's answer for a joint is one record (EMBED's `JointWhole`): what the joint is, its corner or corners, and both images' own values there, which a reader working in enclosures still needs. `joint_point` and `exit_point` are readings of that record."

**After round 3 (shown B's round-2 reply):**

**3. To Ev: show it in my round-2 words, with these changes.**
- Heading: "**Stored, not decided again at read** (flagged because it changes EMBED's parked half)". It is one answer with a consequence Ev should see, not two defensible ones. The other designer and I agree on the substance and on the sentence about `Lift::joints`.
- Why I still show it rather than call it settled: the sentence that settles it is from an agent commit (`ccd4828d6d4`) whose sign-off I could not check, and the branch on the other side belongs to work Ev approved.
- Append to that item: "That method would also stop calling a joint singular where the joint decision does not: at a collapsed side's point where the joint walks no side, and on a net collapsed under the band."
- Replace the clause wording in my text for Ev with the sentence in 2.
- I accept the other designer's sentence for the code's doc: "`Lift::joints` reads each joint's kind, and the line a singular one walks, from the stored decision; it takes no band."

</details>

<details><summary>Designer B, for Ev, as written (first report, then what each round changed)</summary>

In this report "A", "B", "C" and "D" under "The answers" are its own options, not the designers.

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

**After round 1 (shown A's report):**

**For Ev unchanged except:**
- **Replace the Recommendation's second sentence with:** "Whether the joint walks such a line, and which (a pole, an apex, a sheet apex on the side decided, a spline net's collapsed side or two around its corner), should be stored with the joint's element as a label. The line's value is read from one home beside `chart_singularity::singular_points` and moved to the image's copy by its deck. The joint is then a side of the loop along that line, and each end's corner is its meet with the line."
- **Replace answer A's "What changes:" bullet with:** "The stored joint record gets a label naming the singular locus it walks (none, one point or side, or two sides around a corner). It is in memory only; the body is not persisted. The line's value is read from one home and moved by the row's deck."
- **Add to answer A's "What it removes":** "and `props::quad_lane`'s inferred collapsed-side walk (`trim_rectangle`), which reads the side from the lift instead."
- **Replace the "Yours" bullet with:** "Yours: the clause change. Whether to store or re-decide is already settled by the ratified 'Lift::read … no band', unless you want to reopen that."

**After round 2 (shown EMBED's unmerged branch):**

For Ev unchanged except, after answer A's "What it makes true" bullet, add: "A joint's whole reading (its point, both images' own values there, and its kind, which the embedding certificate reads) takes its kind and the line from the same stored label, at no band; the images' own values stay readable beside the point."

**After round 3 (shown A's round-2 reply):**

**2. The clause sentence I would sign** (the other designer's sentence, plus my clause):
> A joint on the chart's singular set holds the singular line it walks there (two, round a net's corner), recorded with its element, and is a side of the loop along it: each image ends on that line, at its own coordinate along it, and the image's own value there stays readable beside that end.

**3. Showing "stored, or decided again at read" to Ev as a choice: fine.** Please add one sentence beside it, because it is the evidence on that choice:
> EMBED's read-time `Lift::joints` already disagrees with the decision it repeats, at the same band: it reads a joint at a collapsed side's point that walks no side, and a whole-`u`-collapsed net's joint, as singular, where `decide_joint` decided both as ordinary joints. Read from what was stored, the two cannot drift apart.

I still lean to stored (likely).

For Ev unchanged except the clause sentence in 2 and the sentence in 3.

</details>

https://claude.ai/code/session_01BJC3B1cF4p5C8uaoTcK91p

---
_Generated by [Claude Code](https://claude.ai/code)_
