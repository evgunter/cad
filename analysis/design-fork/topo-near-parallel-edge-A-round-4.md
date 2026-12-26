# Round 5: decided or picked, and what a dimension answers

## Recommendation (likely)

- **The kernel decides that the edge exists. It picks where the edge stands.** Each of us had one half. I withdraw my answer that a dimension there reads x = 1 with a finding beside it.
- **A dimension to the edge answers with an interval**: 1 m, give or take 1 m. A claim is decided on that interval, and is undetermined where its bound falls inside.
- **The width can be read off the body:** how far the edge stands off each of its two surfaces, over the sine of their angle.
- **The storage stands**, with its claim narrowed to "where this body trims its faces".

I built and ran nothing this round. The runs cited are from my last report.

## 1. What moved me

- **The name.** By `editor-core/src/names/emit_topo.rs` (`split_chords`), an edge on the cutting plane keeps the operand edge's name only where both its faces descend from that edge's faces. Here one is the cut's floor. So its name should be `SectionEdge { face: the slab's top }`: *where the cut meets the top*. By the written numbers that is x = 0, so answering "1" to that name is wrong by a metre.
- **`[intrinsic.no-guess]`.** "Where the geometry does not determine an answer at the tolerance in force, the kernel does not pick one." With the corner 0.3ε above or below the plane, two inputs that ε calls the same, the exact edges are a metre apart. A body needs one place, so the kernel must choose there. An answer does not.
- **A finding beside a number does not repair the number.** `[tolerance.measure]` already says what does: "an enclosure, never a number alone".

**Was my argument answered?** In part.
- "The verdict fixes the place" fails. The verdict fixes that the top does not rise above the plane, and that is all.
- "It is no accident of rounding or order" stands. That is why x = 1 is the right pick, not why it is a fact.
- **Not moved:** the edge goes at x = 1, and nothing is refused at the split.

## 2. What the dimension answers

**"1 m, ± 1 m."** Measured from x = 0:

| Claim | Answer |
|---|---|
| at least -5 m | holds |
| equal to 1 m | undetermined |
| at most 3 m | holds |

**Against Ev's sentence:** the interval holds the edge's exact place, so the answer stays true whichever place the kernel had picked. The pick sets only where the interval is centred.

**The width.** The edge stands 0.3e-9 off the floor's plane, and the sine is 3e-10, which gives 1 m. The certificate already holds the first number: the tracker row quotes a `max_residual` of 3.0e-10 for the same edge in A minus B.

It uses the distance the edge *actually* stands off, not ε. That is the difference from the body bound of the earlier rounds:

| Edge | Bound by ε | This width |
|---|---|---|
| Ordinary, or a 5° draft | ε to 11.5ε | rounding, far below ε |
| The split's | 3.3 m | 1 m |
| A bare shallow crossing at `f64` | 3.3 m | the rounding, about 2e-5 m |
| A line drawn tangent at r = 1 m | 45 µm | about 15 nm from rounding; none if the tangency is known by construction |

**It also covers the rounding breach**, which no earlier proposal of mine did. It does not cover member order: there the edge may lie exactly on the record that was kept. That one is still cured where it is made.

**How a reader tells this edge from one exactly at x = 1.** From the body it can't, and it should not claim to.
- With the corner 0.3ε below the plane, the exact edge is at x = 1 and the answer is still ± 1 m. That is right, since telling the two apart means reading 0.3ε.
- **A minus B gets ± 1 m too, though its x = 1 is written.** This is a real cost: it is true, but wider than it need be. The author can measure to the tool's side, or to the slab's own corner, which keeps its name and its written place. A finer test would read the operation's records (`SplitNaming::on_vertices` lists the split's corners). I would leave it as *Not yet*.

**A pose or a construction that reads the edge** can't carry an interval. Where the width is past ε, it refuses, and names the written thing to read instead. Unsure.

## 3. The principle, and which clauses change

> No answer turns on a place that the kernel picked. A place is fixed by what was written, and the kernel answers with it only as finely as it can show. Where a body needs a place that nothing fixes, the kernel picks one, and an answer that reads it says how far off it may be. A place that is wholly a convention, like the vertex of a closed rim, is not answered at all.

- **`[tolerance.measure]`:** a length read off an edge or a vertex is an enclosure as well. It widens by the edge's distance off its surfaces, over the sine of their angle.
- **`[edges]`:** the PR's bullet says "where this body trims its faces", and adds that this place may be the kernel's pick.
- **`[operations.operators]`:** member order, in its own question, as before.
- **Withdrawn from my last report:** the change to the no-snapping clause. The width says the same thing where it matters.
- **No longer needed for this question:** the change to `[coincidence.door]` and the README line on zero verdicts. Recording the corner is still useful, to say *why* a width is large, so that row can stay at its present priority.

## 4. Correct within ε: of the points, or of a cell's place?

**It follows from 3, and needs no separate question.**
- **The solid's points** are owed to ε. Every body here meets that.
- **A cell's place** is owed as an honest statement: within ε, or with its width.

It does need to be *said*, because `[intrinsic.epsilon]` can be read as owing the cell's place to ε too. One sentence there, under the same yes, is enough. I would point it out to Ev in the PR and not ask it apart.

## 5. How many findings on ordinary parts

**With widths, none.** Nothing is reported unless the width passes ε. For a cut through a corner by equal typed numbers, the distance off is rounding, about 1e-16 m to 1e-14 m. The width passes 1e-9 m only at an angle below about 1e-7 to 1e-5 rad. This is arithmetic, not a run.

**With my last report's rule, too many.** Every corner put on the plane by numbers would report. A box cut corner to corner puts 4 vertices on the plane, so 4 records for one deliberate cut. That is a further reason to drop it.

## For the orchestrator

- **The reply to Ev's question 2:** yes, in the split the kernel picked it. It must pick one place, because the exact one turns on 0.3ε. It keeps the corner that was already there. Storing the line writes down where the faces are trimmed, and question 1 stops that from being told as a fact.
- **My draft reply of last round should not be used.** It said "decided", and defended the number.
- **What remains between the two reports**, if the other designer keeps theirs: the means. Theirs is ε over the sine, refined by recorded Zeros. Mine is the actual distance off, over the sine. The principle is the same.

| Claim | Confidence |
|---|---|
| The place is picked; the dimension must not answer a bare 1 | likely, close to sure |
| An interval, and not a refusal | likely |
| The distance off over the sine as its width, between planes | likely |
| The same at a tangency or on curved faces | unsure: it needs a curvature term, as limb 2 does |
| Poses refuse past ε | unsure |
| The edge's name, read from the code and not run | likely |

**Missing context:** whether the certificate's distance is kept per surface or only as one maximum, and how a vertex where several such edges meet should combine their widths.

