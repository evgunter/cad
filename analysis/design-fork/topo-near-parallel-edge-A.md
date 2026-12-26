# Design report: an edge between two surfaces that part by a tiny angle

"By reading" means read in the code, not run. I ran no kernel code.

## Recommendation

**The edge is the curve that it is, and its description should state that curve. The two surfaces alone cannot say where it is.** Keep the body. For every edge whose curve is known in advance, which includes every straight edge between two planes at any angle, store `Intersection { pair, selector: Structural }`. The structural selector holds the curve's image in each surface's chart. Do not store a witness point there, and do not read an angle to choose the form.

**Reason.** Within ε, two surfaces share a region and not a curve: all points within ε of both.
- Where they cross steeply, the region is a thin tube, and the pair names the edge.
- Where they barely part, it is a wide strip. In the witness body it runs more than a unit from the edge to the planes' line. The pair then only says "somewhere in here".
- A witness ("the branch through this point") adds nothing true there, because no branch passes near the point. The only record of the edge's place is its carrier, which is meant to be a cache of the description.

This finishes a decision Ev already made (PR 5216, 2026-10-16). It does not add a kind.
- `[edges]` says a curve known in advance is structural: "a closed form of the surfaces' contact or crossing, or a curve chosen to lie where they overlap in 2-D". A line between two planes is one or the other at every angle.
- Plane pairs were never moved to that form.

Confidence:
- Body legal: **sure**.
- Structural for plane pairs: **likely**, close to sure.
- The same for other closed-form pairs: **likely**.
- Curves found by a search (last row of the curve-kinds table): **unsure**.

## Premise check

1. **"The certificate never asks whether the edge is the planes' crossing" is true, and Ev has approved that.** PR 9975 (merged; Ev, 2026-12-23: "looks great!") says an edge is certified for lying within ε of both surfaces "even where they exactly meet farther away". It is `geom-brep/README.md` C2, "An edge is placed by its distance from the surfaces". Its accepted example has the exact curve 0.45 mm away. For two planes the gap falls linearly towards their line, so the strip between always lies within the tolerance that rule grants. The certificate and the body are not the defect.
2. **The defect is the selector, plus one reader that takes the pair for the line.** In PR 9975's case the edge is a wall's rim and is stored as that row, so its description does say where it is. The plane pair has the same geometry and says nothing.
3. **An angle reading answers the wrong question.** `seam_reading` asks whether the surfaces part past the band within the faces' reach. `describe_edges` uses the answer to conclude that the pair locates the curve. That second property depends on offset over sine, and not on reach (`[intrinsic.meaning]`).
4. **The tracker row reads tier 3 too widely.** `TransverseNotIntrinsic` refuses only the conventional forms (`Chart`, `OnPair`). An `Intersection` with a structural selector passes.
5. **PR 10868 is half of this answer, and contradicts the other half.**
   - Its README text says a line between two planes "is known in advance too, whatever way it is named".
   - Its code certifies such a line by incidence at any angle, but keeps the witness, commenting "Two planes that meet have one line, which states itself". That sentence is false here.

**Status of the PRs named**

| PR | Status |
|---|---|
| 10745 | approved by Ev, merged |
| 8544 | approved, merged (bound of ε per operation) |
| 10863 | question 1 approved 2026-12-26; question 2 and "a run merges whole or not at all" still open |
| 10986 | open, no answer |
| 10868 | open, no Ev comment; builds 10745 |
| 11333 | open draft; builds 10863 question 1 |

## What it means

**The rule.** An edge between two surfaces lies within ε of both. Its selector says which such curve it is, and nothing places an edge from the pair alone unless the pair is shown to hold one curve there to within ε.

**The stored form.** Today's `SharedRow` holds one image per surface but admits only rows, meaning images parallel to a chart axis. On a plane that depends on how the plane's frame happens to be turned, so a diagonal line in a plane is "no row" (by reading, `harmonic_row`). That breaks `[intrinsic.contingent]`, and `analytic_shared_row` still has it in 10868. Widen the form to any closed-form image and name it for that, for example `SharedCurve`.

**By kind of curve**

| Edge | Description |
|---|---|
| line between two planes, any angle, parallel records included | structural |
| arc or ellipse left between two near-parallel plane records | structural. Today it can be stored as the "intersection" of two planes, which is never an arc (by reading) |
| closed-form curved pairs: a ruling of a plane nearly tangent to a cylinder, a circle of near-equal coaxial surfaces, a plane's ellipse on a cylinder | structural. The near-tangent ones have the same wide strip, about √(2rε) across |
| a rim or row of a spline wall | structural, as now |
| a curve found by a search | witness, where the pair's branch is shown to pass within ε of the edge. Otherwise the surfaces overlap there to within ε, so the curve is stated by its spline image in each chart. This is a choice of form, so in band takes the general form and nothing refuses. *Not yet*; it needs its own row |

**Doors that write a description**

| Door | What it does |
|---|---|
| `describe_edges`, `describe_section_boundary`, `describe_at_rest`, `reask_pair` and its callers | ask only "one surface record or two?", which `[topo.one-record.rest]` already says ("No value is read"). One record gives `Chart`. Two give the edge's own curve, imaged in each chart. No angle is read for a closed-form curve |
| the merge (`Body::one_record`) | a face moves to a new record, the edge keeps its curve, and its image is taken again in the new chart |
| graft | keys renamed, images kept |
| `slit::part`, a new section edge | states the curve it drew |
| the attachment gate (`EdgeCurve::certify`) | refuses a witness on a closed-form pair, so no door can drift back |

**Readers**

| Reader | What it does |
|---|---|
| `edge_join::joinable`, planar case | stops concluding "same pair, so one line" unless the pair is shown to hold both edges. Otherwise it asks whether the chord between the two far vertices holds the removed vertex within ε |
| `straight_edge::course` / `line_through` | already sound: a wrong plane direction only widens its reading. It must read the planes, not infer "they cross" from the description |
| offset, shell, `replace_face` | first ask whether the stored images on the moved charts still agree within ε. If so, keep them. If not, derive the section |
| a corner solve | meets the third face with the edge's curve, not with two near-parallel planes |
| STEP export | unchanged: it writes the carrier |
| STEP import | takes a printed line that lies on both planes within ε as the edge, as a native body states it |
| fillet, or a convex/concave question | reads the angle itself and refuses if undecided (PR 10745) |

**Tier 3.** Each image is within ε of the carrier, and the faces part. There is no check of the distance to the pair's own line.

**Afterwards**
- *Rigid motion:* the images stand, since the charts move with the surfaces, and nothing is asked again.
- *Trimming:* today the description depends on how far the faces reach. Cut the finished body down to a reach near 9 and the same edge reads 2.7ε, in band (worked from the angle, not run). Under the rule the description does not change.
- *Offsetting both planes by d:* the images part by d times the angle, so at 3e-10 they are kept up to about d = 3 m. Re-deriving would move the edge a unit, past anything standing between.
- *Offsetting one plane:* the images part definitely, and the section runs far away. The operation then refuses at its corners, which is right.

**Worked example.** For A minus B at length 50 the body is unchanged: 7 faces, volume 103. Edge 3v5 stores `{7v1, 14v1}` with "the line x = 1" as an image in each plane, instead of a point and a pair whose line is x = 0. The refusals at lengths 5 to 40 come from other decisions and do not move; length 40 is PR 11333's.

**What it leaves possible.** Two valid bodies within ε of each other can have this edge a unit apart. That is what PR 9975 accepted. It is a fact about ε, and each body now says which one it is.

**Reversible:** yes. The change is confined to the selector and its constructors.

## Alternatives

- **B. Choose by distance: a witness where the pair's line is within ε of the edge, the stated curve otherwise.** The closest rival, and defensible. It is true wherever it stores a witness, and it stores less for ordinary creases. It lost because it gives one class two forms with a threshold between them, so a body and its re-imported copy could differ by rounding, and every reader still handles both. I use it only where a witness is needed anyway.
- **C. Keep the witness, say an `Intersection` names only the pair, and mend the readers.** The smallest change. It lost because the carrier becomes the only record of the edge's place. That is `OnPair`, which Ev had removed after asking how a form can be "not determined by the pair but also not specify any further information".
- **D. Refuse to hand out the body.** It lost because the solid is not in doubt, and PRs 10745 and 10863 both reject refusing sound solids at small angles. It would also turn on face size.
- **E. Hold the edge to the planes' exact line, by moving or refusing it.** Moving it a unit is snapping (`[topology.conventions]`) and can carry it across other vertices. Refusing reverses PR 9975.
- **F. `Chart` in one of the two faces.** It lost because it favours one surface (Ev on 5216: "it's important that it's still symmetrical there") and calls two records one.

## Ratified text

**"Every two-surface edge is an `Intersection`" stays.** Its meaning needs stating. Suggested edits, principle first:
- **DESIGN `[edges]`, table row and lead:** "a curve that lies on both S₁ and S₂ to within ε. The pair says which surfaces, and the selector says which curve. Where the surfaces barely part, many curves lie on both, and the pair alone places none of them."
- **DESIGN `[edges]`, selector bullet:** "a witness is admitted where the pair is shown to hold one curve, to within ε, at the edge", with the angle margin as today's means.
- **`geom-brep/README.md`, "Edge descriptions":** the margin sentence likewise. Add that a line between two planes is structural, and that images are any closed form and not rows only.
- **`topo/README.md` `[topo.one-record.rest]`:** "two records are a curve on both, stated by its image in each".

**Is it a question for Ev?** The code half is not: it builds PR 5216, and I would proceed. The DESIGN wording binds future work, so it needs a short `[ev]` PR with one question: *May a description be required to say where its edge is, so that the pair alone never does?* On no, take C.

**Provenance**
- PR 5216's framing ("when we know in advance what some curve is going to look like") is Ev's own words.
- PR 9975 is agent text that Ev approved knowingly.
- `[topo.one-record.rest]`'s wording I trace to agent commits. "Two records are" goes back to 48c16fc295, titled `[ev]`, whose PR I did not open.

## For the orchestrator

- **Order.** Build after PR 10868, which supplies the angle-free certificate for plane lines and the carrier reading in `edge_join`. Ask its author to drop "which states itself" and to stop excluding plane pairs in `adopt.rs` and `build.rs`.
- **10868 does not cure the join.** Its `joinable` still joins by the pair alone where the planes read `Transverse` at the vertex, as they do at length 50.
- **Possible wrong result, worth a repro first (by reading; unsure any body reaches it).** `join_one` replaces two planar edges by the chord between their far vertices. If a pit floor's boundary with the leaning top has a corner, both edges store the same pair. The join would then delete the corner and cut across it. The chord is still within ε of both planes, so the certificate and tier 3 would pass. Try the witness with a wall whose outline turns 45° where it meets the leaning slab. File it if it reproduces.
- **Likely round-trip failure (by reading).** Import builds this edge from the pair and compares it with the printed line (`on_description`), a unit off, so the body's own export should refuse. `[tolerance.boundary]` promises otherwise.
- **To measure.** At `Interval`, the planar join by pair needs no reading today. The chord question may be wide over a box where a vertex slides along its edge. Keeping the pair's answer where it is shown to hold both edges should cover ordinary creases.
- **Home.** This is a unit of SELECT (`onpair-has-no-incidence-lane-on-a-spline-adjacent-pair`, units 2, 3 and 6). The tracker row should point there.

**Missing context.** Nothing blocked the design. I did not check whether any body today has a searched curve more than ε from its pair's branch, beyond PR 9975's statement that one certified at 900ε. I did not follow `boolean/join.rs`, `chord_join.rs` or `offset_axial.rs` to the end, so the list of doors may be short.

