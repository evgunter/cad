# Designer C: a measure is a statement about the points of the faces; no place is part of it

**Terms.** *Offset*: a point's signed distance from a carrier along its normal, or for an axis its distance from the axis. *Span*: greatest minus least offset over a set of points. *Region*: the set of points a measure speaks for. *Lean*: a small turn of one part against the other.

## Recommendation

1. **`distance(a, b) = d` and `gap(a, b) = d` mean that every point of the region stands `d` from the other's carrier, to within ε.** They have a value exactly where that is true of some `d`. Otherwise they refuse, giving the least and greatest offset and pointing to a clearance.
2. **The number is the middle of the offsets, and "parallel" means half the span is at most ε.** Both come from how far the region runs *along the direction of the lean*, not from a ball about a point. No centre is chosen.
3. **A lean has no single derivative, so none is reported.** A sensitivity becomes the range of the derivative over the region. For a parameter that does not lean the faces, the range is one number.
4. **Two axes get two measures.** `distance` is how far apart two parallel axes run, and refuses otherwise. A new one, `miss` (name open), is how far two crossing axes miss each other. Today `distance` silently switches between them.
5. **The region is the operands that have an extent.** An unordered `distance` reads both. A `gap(outer, inner)` reads the inner face from the outer's carrier, as its contract already words the roles.

Confidence: 1, 2 and 4 *sure*. 3 *likely* on the form, *sure* that one number is wrong. 5 *sure* for `distance`, *likely* for `gap`.

## Premise check

- **"Which place?" is the wrong question.** Where the faces are decided parallel, every place gives the same value to ε, which is all the model says. Only two readers can see the place: the verdict (through the lever) and the derivative by a lean. Fix those two and the place cannot be observed.
- **The lean's derivative describes nothing the measure can do.** A 100 mm disc reads up to 2e-8 rad (ε / 50 mm). At 50 mm/rad that moves the value by 1e-9 m, which is ε. In general, wherever the measure exists, a lean moves it by no more than ε at any point. So 0 and −25 mm/rad are both artefacts, and a better centre would only be a third.
- **An undefined derivative of the cover's centre is not an obstacle.** The centre's own motion enters the value multiplied by the tilt, which is already under ε over the region.
- **A ball is the wrong shape for a lever, quite apart from its centre.**
  - A 1 mm tall rim of radius 50 mm, its axis leaning 5e-8 rad, is charged 2.5ε by a ball. Its axis moves 0.025ε over the rim's height.
  - A 2 m × 20 mm beam rolled 1.75e-8 rad (1e-6°) about its length is charged 17.5ε. Its points move 0.175ε.
- **The brief's item 5 is a defect in the vocabulary, not in a lever.** The common perpendicular is a correct answer to a question the author did not ask.

## 1. What each measure says

| Measure | Statement |
|---|---|
| `distance`, two plane faces | every point of either face stands `d` from the other's plane |
| `distance`, two axes | along both faces they were read off, the axes run `d` apart |
| `distance`, a point and anything | the point's distance from it. The point is the region, so no test |
| `miss`, two axes | where the two lines pass closest, they pass `d` apart |
| `gap(outer, inner)`, plane faces | every point of the inner face stands `d` outside the outer's plane |
| `gap`, a round face in the pair | the inner's touching line or point stands `d` outside the outer, all along the inner face |

- **Why `distance` reads both faces.** It is unordered, so it must be true from either side. Two 10 mm pads 2 m apart, leaning 1e-7 rad, each lie within 0.5ε of a parallel plane, yet the offset read from one and from the other differs by 200ε. No one distance exists, so it refuses.
- **Why `gap` reads the inner alone.** Its operands have roles. Each of those two gaps is true as worded.
- **`distance` of two cylinder faces should go** (*likely*). It returns the distance between the axes, which says nothing of the faces' points. The author writes it over the two axes; `gap` is the faces' measure.
- **A pose read off a face is that face's carrier, with the face as its region.** So two planes read off faces mean what the faces do, unsigned.
- **A pose with no face** (a written datum) adds nothing to the region. A hole's axis against a datum axis is then read along the hole, where today it refuses. Two written datums are read over the session box, as `geom-core/README.md` already allows where no geometry is in hand.

## 2. The number and the derivative

For two planes the offset is affine over the region: `f(x) = f(p) + g·(x − p)`, with `g = n_b × (n_a × n_b)`, zero when they are parallel.

- `Cover::range_along(p, g)` already gives the least and greatest `g·(x − p)`. It is linear in its direction, so nothing divides by the tilt, and a tilt of zero costs nothing.
- For a flat face bounded by lines and arcs that range is the face's own. It does not depend on seams, charts or how the face was made (by the method's doc and my own check, not a kernel run).
- For two axes `g` is the relative direction and the region is the faces' window along the axis.

**The derivative.** By a parameter `s` it is `f'(p) + g'·(x − p)` over the region, a range with exact ends. `Measure` hands its reader, beside the value, a record of the tilt `g`, the region and `p`. **This is a new record that flows to a reader, so the PR must state it** (PR 7141). Its two readers are the sensitivity report and the refusal that states the range.
- A definition over measures multiplies each range by its own derivative in that measure (seed the measure's output) and adds them.
- `contribution` and `rss` take the end of greater size.
- The report says: "by `lean`: −50 to +50 mm/rad across the face; the faces stop being parallel past 2e-8 rad".
- No decision reads a tangent, so E4 and E9 stand.

## 3. What "parallel" has to show

*Half the span of the offsets over the region is at most ε.* The reported number is then true at every point to ε. Two far points may differ by 2ε, which is right: what is promised is the number, not the difference.

- **`f64`**: the half-span as a margin, in the ordinary band. No rounding term.
- **`Interval` over a box**: the enclosure of the half-span is at most ε, so it holds at every member. Under `Sym`, faces parallel by construction have `g` identically zero, so the box's width should cost nothing (*likely*, not run).
- **Duals**: decided on the value channel. The tangent of `g` goes to the record only.
- **Which side the bound errs on**: the measure acts only on Zero, so an upper bound is sound. Saying "these *are* at an angle" needs two actual points of the region; from the cover alone the refusal says it could not show them parallel. Today's two-axes arm acts on both signs, and splitting off `miss` ends that.
- **`miss`** needs the axes decided *not* parallel, and their closest place inside the session box, since the model has no points outside it.

## Worked cases (ε = 1e-9 m, K = 10; my arithmetic, not a kernel run)

| Case | Answer |
|---|---|
| 10 mm cap over the 3-4-5 wall, 4.1e-8 rad | half-span 0.2ε: reads, wherever drawn. Over two 100 mm faces it is 2.05ε: undecided, truly |
| Disc r = 50 mm over a 100 mm plate, turned or extruded | same verdict, and −50 to +50 mm/rad for both. A 0.1 mm corner chamfer moves an end by at most 0.07 mm/rad |
| 100 mm flange, 1 mm plate, lean 14ε per metre | `distance` 0.7ε: reads (up to 20ε per metre). `gap(flange, plate)` reads up to 2000ε per metre, at ±0.5 mm/rad |
| Two pins 10 mm apart, lean 1e-6 rad | `distance`: 20 mm long, 10ε, at the band's edge; 30 mm, 15ε, not parallel. Refuses either way, never 0. `miss`: closest at 10 km, outside the box, refuses. A lean of 1e-8 reads 10 mm |
| Two pins that cross | `distance` refuses and names `miss`; `miss = 0` holds |
| Boss at the end of a 2 m beam, lean 1.75e-8 | `distance` 17.5ε: refuses. `gap(beam, boss)` 0.09ε: reads the boss's height |

**Least comfortable case.** A 100 mm plate leans by 0.001°, so its thickness varies by ±0.9 µm. The author wants "at least 9.5 mm", and `gap` refuses because there is no one number. `clearance ≥ 9.5` answers it, over a box too, but gives no value. So a stackup over any real angular tolerance has almost all its mass refused, now and under this answer. The report must then say "ask for a clearance", not show a sensitivity of 0.

## 5. Ratified text

**E3's last paragraph contradicts itself.** "Constant separation" and `sin θ · L` over the whole extent are two promises, and neither says which number is reported. It was agent-written after a design conversation with Ev (commit 5b17b062, "ERROR-DESIGN revision E12 (proposed)", merged by PR 1712). Its reason, retiring a 1 m floor, stands. I did not find Ev's own words on the lever. In its place:

> **A measure between two parts is a statement about their points.** It reports `d` where every point it speaks for stands `d` from the other's carrier to within ε, and refuses, with the least and greatest, where no one number does. A distance speaks for both operands, and a gap for its inner one. An operand without an extent adds no points. *Today's means:* half the span of the offsets, read along the direction of the tilt, is decided zero, and the middle is reported. The value does not say where it was read, and no reader may depend on it.

- **E4, add:** "Where a parameter leans the faces, the derivative differs from point to point, and the sensitivity is its range over them."
- **E5, `per_param`:** each sensitivity is a range, and the contribution takes its larger end.
- **CHECKS.md's table**, one row becomes two:
  - "a centre on an axis, two axes that are one: `Distance = 0` between the poses";
  - "two axes that meet: `Miss = 0`".

  The condition "two axes read parallel" goes, and with it `axes_parallel` and the `coaxial` flag in `at_rest.rs`. That condition exists only because `Distance` meant two things, which is the best evidence for the split.
- **DESIGN `[assertions.quiet]`**, poses row: the same split. Contact, flush and interference rows are unchanged, since what they quiet lies on both faces.
- **`geom-core/README.md`, "The consumed extent"** already says a datum free along an axis is read at the middle of the window, and that a direction is read "as far as that runs along it". That supports this answer over the ball. Add: "A verdict that a separation is one number reads the region's range along the tilt, and needs no point."
- **Kept:** "A lever is read from the geometry that its verdict is used over" (PR 7141), "Nothing at `f64` holds or decides a rounding bound" (PR 8299), no floor, one ε.

## Alternatives, as final states

- **B. The measure is the least offset, at any tilt** (with a "greatest" beside it). No parallel test, and leaning stackups get a worst case. *The strongest rival*: `gap` of a face and a line edge already works this way, by its lower end. It loses because under a real tilt the outer's carrier no longer stands for the outer face. A small plate leaning 5° under a wide flange would read about −4 mm at a flange point nowhere near it, a false interference. Clearance answers with the faces themselves. It can be added later as measures of its own from the same record, so choosing A closes nothing. Ev should take B if a leaning stackup must have a *value*.
- **C. A better place** (area centroid, smallest enclosing ball). Construction-independent, and the smallest change. It still reports 0 for a disc's lean, which tells a stackup's reader that the lean does not matter, and a ball's lever still over-refuses rims and beams.
- **D. The PR as it stands.** Verdict and derivative depend on the seam.
- **E. Report no sensitivity for a leaning parameter.** Honest and simpler, with no range to carry. It loses a figure the reader can use: angle times reach is how an angular tolerance is converted by hand. It is the fallback if the record is judged too much.
- **F. Clip each axis to its face.** Fails for two bores in line, which would read their spacing, and for radial holes whose axes meet in an open hub.
- **G. Keep one axis `distance`, bounded by the session box.** Pins leaning 1e-4 rad meet at 100 m and would still read 0.

## For the orchestrator

- **PR 11261**: its move from the stored origin to the faces is right. The ball and its centre would be replaced by the range along the tilt; its reviewer's four red rows are good acceptance tests, but the disc-derivative and chamfer rows must compare ranges.
- **Questions for Ev**: (1) the meaning, with a range for a lean; (2) `miss` as its own measure; (3) `gap` reading its inner face alone. If (3) is no, use both faces everywhere and nothing else changes.
- **Off the question, not filed**: `gap` of a face and an edge takes the lowest point, while `gap` of a plane pose and an edge requires parallel. One word, two meanings; the second also tests the whole span where this answer tests half.
- **Not checked**: the derivative of an unsigned distance at 0 (two axes that are one), where the norm has none; whether `face_cover` is equally tight on curved faces however they are cut; anything in a kernel build.
- **Exposure**: I opened none of the excluded files. The tally file's name is in the brief itself.
- My script is `/tmp/claude-0/s/270476446790/scratchpad/measured/C/a.py`.
