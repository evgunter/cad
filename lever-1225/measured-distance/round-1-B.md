# Designer B: what a measured distance means between parts that are not quite parallel

## Recommendation

**A measure between two parts exists only where it is one number: every point it speaks of has the same offset, no two differing by more than ε. The number reported is the mean of those offsets over the faces, which depends on the faces as sets of points and on nothing else.** Where the offsets differ, the measure refuses and says so. "Nowhere closer than c" is then a clearance, which already reads any two faces.

| Measure | In the author's words | Speaks of |
|---|---|---|
| `gap(outer, inner)`, two flat faces | every point of the inner face stands g off the outer face's plane | the inner face |
| `gap`, a round face involved | the line where the two would touch stands g off, all along the inner face | the inner face's stretch along the axis |
| `distance`, two flat faces | every point of either face stands d from the other's plane | both faces |
| `distance`, two cylinder faces | the axes run d apart all along both parts | both faces' stretch |
| `distance`, two axes | the same where parallel; otherwise they pass d apart *at the parts* | both faces' stretch |
| any pair with a point; two spheres | unchanged: one offset, no parallelism asked | the point or centre |

A face's **stretch** along an axis is its projection onto that axis. **Spread** is the greatest difference between two offsets that the measure speaks of.

Three parts, separable:
1. **The test and the place come apart.** "Parallel" means the spread is decided Zero, and needs no centre. The mean is the number. (`sure`)
2. **`gap` is read over its inner face alone**, since the roles are authored and the code already says "`outer` is the face the gap is read from, `inner` the face read". `distance` has no roles, so it asks both. (`likely`; keeping "both" for `gap` too is the defensible alternative)
3. **Two axes that are not parallel have a distance only where their nearest points lie beside the parts.** Otherwise it refuses, saying where they come closest. (`likely`)

## Premise: corrections

- **"At which point?" looks like the question because the verdict and the number share one ball.** Split them and most of the difficulty goes. The value is safe at any point of the region; only the verdict's region and an advisory derivative ever depended on the ball's centre.
- **The missing derivative of a cover's centre is not an obstacle.** Moving the place by dp moves the reading by (tilt)·dp. Once the spread W·tilt is at most ε, that is at most (ε/W)·dp, about 1e-8 of dp for a 100 mm face. What matters is *where* the place is, not how it moves.
- **A sensitivity to a lean holds only inside a tiny chamber.** Over a 100 mm face the measure stops existing at a lean of 1e-8 rad. A document that tolerances a lean by a milliradian gets refused mass, not a worst case, whichever place is chosen.
- **E3's lever errs toward refusing only for faces.** For two axes, "not parallel" is not a refusal: it serves the common perpendicular. A longer lever there reads more tilts as crossing. This is where the pins' 0 comes from.
- The numbers in the brief that I recomputed agree: −25 mm/rad (the ball's centre sits halfway to the rim) and the refusal starting at 8ε.

## The test for "parallel"

Let `v = n_b − (n_a·n_b)·n_a`, the part of one normal (or axis) across the other, of length sin θ.
- **Flat faces:** the spread is the greatest less the least of `x·v` over the region.
- **Axes:** the spread is `|v|` times the length of the stretch.
- `v` is never normalized, so nothing divides by a tilt that vanishes (`[simple.conditioned]`).
- The region's width is not a radius from a centre, so any two points agree to ε. That settles the brief's item 4.
- `topo::cover::face_support_along` is documented as exact to rounding on line and circle edges, so a turned and an extruded disc read alike. On ellipse and spline edges it is an upper bound, which can only refuse early. It is `pub(crate)` and takes a unit direction today; both would change.

| Scalar | What has to be shown |
|---|---|
| `f64` | the spread is decided Zero at the band; no rounding allowance |
| `Interval` over a box | the spread's upper end is within ε for *every* member. A box that varies the lean is split, and refused where the spread passes ε |
| dual | the same decision on the value channel; the tangent decides nothing (E4, E9) |

Two parts turned *together* by a toleranced angle must cancel in `v`. That rests on the identity tier (E12), as today's cross product does. I did not check that `v` reduces there. (`unsure`)

## The place, and what the derivative means

**The number is the mean offset over the area**: for `gap`, the offset of the inner face's centroid from the outer's plane; for `distance`, the separation read midway between the two faces' centroids. Along an axis it is read at the centroid's station.

- It may depend on the faces as sets, and through them their boundaries. It may not depend on seams, corner counts, construction, or where a sketch was drawn.
- The mean is the only candidate that is itself a statement about the whole face, and its derivative is the mean of every point's rate. A cover's centre, a corner mean and a stored origin are all bookkeeping.
- **To a stackup's reader** the sensitivity is "how fast the average gap moves". For a disc leaning about its own middle that is 0. The rim moves at ±50 mm/rad, and what reports that is the refused mass and the `LOCAL ONLY` mark that E4 already puts beside the row. No new record is needed.
- The centroid needs no certified quadrature: an error e in the place moves the number by at most ε·e/W. Closed form where edges are lines and circles, any convergent sum otherwise. I found no face centroid in the tree, so this is new code.

## Worked cases (ε = 1e-9 m, K = 10; script `/tmp/claude-0/s/270476446790/scratchpad/measured/B/n.py`)

| Case | Answer |
|---|---|
| 10 mm cap (inner) over the 3-4-5 wall, 4.1e-8 rad off | spread 0.41ε along a side, 0.58ε on the diagonal: reads, wherever drawn |
| the same with the wall as inner | reads for a wall up to 24 mm, undecided to 244 mm, then not parallel; `distance` likewise |
| 100 mm disc over a 100 mm square plate | reads up to a lean of 1e-8 rad, turned or extruded alike. Sensitivity to a lean about its middle: 0 for both |
| 100 mm flange as outer, 1 mm plate as inner | reads up to 1e-6 rad, so all of 8 to 14ε per metre reads |
| the plate as outer, the flange as inner | reads to 1e-8 rad, then undecided. True: the flange's rim is not one offset from the plate's plane. The recourse is to swap the roles |
| pins 10 mm apart, 50 mm long (my assumption), leaning 1e-6 rad | spread 50ε, so not parallel; closest 10 km up, off the stretch of 0 to 50 mm: **refuses**. Both assertions go unanswered, neither falsely held |
| the same leaning 1° | closest at 0.57 m: refuses (main says 0 apart) |
| pins crossing at mid-length, 45° | inside both stretches: reads 0, or 1 mm if they miss by 1 mm |
| a T-joint whose branch starts at the main's wall | reads 0: the main's own width puts the crossing inside the branch's stretch |
| a pipe elbow's two legs, 90° or 45° turn | reads 0 |
| 10 mm boss (inner) at the end of a 2 m beam | `gap` reads up to 1e-7 rad, *at the boss*; `distance` only to 5e-10 rad, since the beam's far end is not one distance from the boss's plane |

**Least comfortable: a truss node.** Two struts at 60°, cut back 100 mm from the node, have axes that meet at 0 while their stretches begin at 33 mm. The measure refuses, though "these axes meet" is a real requirement. The recourse is `distance(node point, axis) = 0` for each strut, which exists today and also states that a third strut meets there. I accept this, because no line separates it from the 1° pins except a chosen angle or length.

**Second:** two 10 mm pads 2 m apart on a beam, one leaning 1e-6 rad. `gap(A, B)` and `gap(B, A)` both read, and differ by up to 2 µm. Each is true as worded, but "an opposed pair reads the same in either order" stops being true. `distance` refuses the pair.

## Axes and planes read off faces, against the faces

- **An axis read off a face is that line beside that face.** Against a parallel axis it reads what the cylinder faces read. It adds only the crossing case.
- **A plane read off a face should mean the same as the face**, with the material side forgotten. Two plane poses have no row today; if one is added, it is this one and not a new meaning.
- **A datum axis has no stretch of its own.** Against a pin's axis the pin's stretch is enough, so that refusal can go. Two datum lines still refuse. (`likely`)

## Ratified text

**Provenance.** E3's lever comes from PR 1712's body: agent-written, answering Ev's question "what goes wrong with zero separation". Ev's point there, that the *verdict* is what is consumed and no fixed length belongs in it, is kept. "Of both operands together" was the agent's means. I read the PR through the API and found no comment ratifying that phrase; the clone is shallow, so its history stops in December.

**E3, replace the last paragraph with:**
> **A measure is one number, or it refuses.** A measure between two parts says that every point it speaks of has the same offset. A `gap` speaks of its inner part, read off the outer; a `distance` speaks of both. So what is decided is the spread, the greatest difference between two of those offsets, with no floor and no fixed length. Where the spread is zero to within ε, the number is the offsets' mean over the faces. It depends on the faces as sets of points, never on how they were made or where they were drawn. Where it is not zero, there is no one number, and a clearance says what is meant.
>
> **Two axes that are not parallel have a distance only beside their parts**: the length of their common perpendicular, where both its feet lie within the stretch that the two parts cover along each axis. Lines that come closest elsewhere refuse, since that says nothing of the parts.

**E4, add:** "A measure's sensitivity is the rate of its mean. A parameter that tilts the parts moves their points at different rates, and the measure ends where the tilt passes ε, so the rate holds only in that chamber."

**CHECKS.md table:** split the pose row. "A centre on an axis, or two axes that are one" keeps "`Distance`, two axes read parallel". "Two axes meeting" becomes "`Distance` between the axes, which reads where they meet beside the parts". A crossing found between two faces lies on both, so I expect its row to stay sayable (T-joint checked; not proved for every trim).

**DESIGN `[assertions.quiet]`:** kept. "Every point of the inner face lies on the outer's plane" is what `Gap = 0` needs for a contact and a flush pair. Add that either order may say it, which `Saying::orders` already tries.

**`geom-core/README.md`, "The consumed extent":** its "any point is sound provided the datum and its lever are read at the same one" is right for a *verdict* and wrong for a *reported number*. Add: "A number that is reported is not read at a point chosen for its lever: it is a mean over the extent." Its rule that a verdict acting on every sign reads the extent from both sides contradicts E3's "an upper bound errs towards refusing" for axes. The foot test above resolves that.

**Ev's bounds:** PR 7141 (lever from the consumed geometry) and PR 8299 (no rounding bound at `f64`) are both kept.

## Alternatives, as final states

| Answer | Why it lost |
|---|---|
| **The least offset, no parallelism asked.** Defined at any lean; stackups over a lean would certify | It is the measured minimum that E3 retired in favour of `clearance`. `Gap = 0` would hold for a face touching along one edge, so it could not state a flush pair. At exactly parallel, the usual nominal, its derivative is a tie between corners |
| **A range as the value**, assertions asked of every point | Truest in principle, but every definition over a measure would need range arithmetic at `f64`, and a nominal would not be a number |
| **PR 11261 with a better centre** (cover centre, smallest enclosing ball) | Fixes the disc. Leaves item 4, the axes, and one centre serving two purposes |
| **`gap` over both faces**, as E3 says now | Coherent, order-independent, and the easier to loosen later. Refuses the boss on the beam above 5e-10 rad, though its height is one number. My second choice |
| **`gap` over the part where the faces overlap** | Closest to a contact, but undefined for a flush pair or offset pads, and its region jumps as an overlap vanishes |
| **`gap` over whichever face is steadier** | The number jumps when the choice flips, and nobody wrote the choice |
| **Two axes: parallel only** | Simplest, but leaves the crossing-cylinders finding with no assertion that quiets it |

All are reversible: nothing stored changes, only which measures read.

## For the orchestrator

- **Confidence:** splitting test from place `sure`; the mean as the number `likely`; inner-only `gap` `likely`; the axis rule `likely`; that the stackup report warns well enough of a lean through `LOCAL ONLY` and refused mass `likely` (read, not run).
- **What Ev should decide:** (a) one number or refuse, against a least value; (b) `gap` over its inner face alone; (c) the axis rule, with the truss as its cost.
- **Not covered by any option but overlap:** two large faces that touch over a small overlap and lean by more than ε over each whole face. The contact can be found while `gap` refuses in both orders, so no assertion quiets it. Main has this too.
- **The reviewer's disc-verdict probe** (100 mm, 10ε per metre) lands exactly on ε under this test. Move its lean off the edge.
- **Off the question, worth an issue:** a `gap` between a line edge and a flat *face* reads the edge's lower end at any lean, while the same edge against a plane *pose* must be parallel. By the rule here both should ask for one number. I did not check whether any census row needs the leaning reading.
- **Not done:** no kernel build and no probe run. The table is from my script, on exact shapes.
- **Seen of what was barred:** only the title of the pins' tally file, in a diffstat. I did not open it, the fork log, `analysis/`, `lever/briefs`, PR 11261's comments, or other designers' files.
