# Fork 1: over which extent is a fact about a pair of surfaces read?

## Recommendation

**Read a fact about two surfaces over the region where its answer is used. A *claim* about points may be asked again over any region. A *choice* that the result is built from is made once per pair per operation, held, and never made again by a reader that needs less of it.**

- **Claim**: a statement about every point or some point, e.g. "every point of these faces lies within ε of that surface". One reading takes the region as an argument.
  - A claim true of a region is true of every part of it, so no two readers can hold answers that contradict each other.
  - "One surface" is a claim over both faces, whole.
- **Choice**: which curve stands for the section, how many pieces it has, where it crosses itself. Two choices do not combine: a line pair and a hyperbola for one section are two descriptions of one curve.
  - The section is a choice over the region where the pair's faces can meet, taken over all of those faces together.

**Most of this is already ratified, case by case.** The brief missed the two closest rulings.

| Ruling | What it settled | Ev |
|---|---|---|
| PR 8582, 2026-12-06 (`crates/topo/README.md`, tier 3′) | A number "is read over the extent that its verdict is used over": a touch over the faces' meet, a coincidence over both faces, whole | "sounds good, i think!" |
| PR 10628, merged 2026-12-24 (C3, `crates/geom-brep/README.md`) | Two analytic surfaces' section is read over the region the pair's own faces can share, all of them together. Replaces PR 6127's one region per operation | "this sounds good!" |
| PRs 6511 and 8544 (`[coincidence.door]`, `[verdicts.closeness]`) | A one-surface verdict moves only faces it was read over; an act reads what it moves over the region each covers | approved |

**So the `[ev]` PR should not reopen the extent.** It should ask two things:

1. May `[one-way.readings]` state the rule above, for every operation and not only the Boolean?
2. May C5's "In the band it escalates" be narrowed to structural questions? (Below.)

Confidence: **sure** on the claim/choice split and on the two extents; **likely** on question 2; **likely** on how the offset doors meet the rule.

## Premise check

1. **"DESIGN does not say over what extent."** True of DESIGN, not of the design. The crate pages above say it, and `crates/geom-core/README.md` ("The consumed extent") has the general form: the region a verdict is used over. What is missing is one place that joins them, and the claim/choice distinction.
2. **"One fact, several extents" is two facts.**
   - The glue asks whether two *faces* can share one record. The section value asks whether the two surfaces part anywhere the faces *meet*.
   - Both can be right with different answers (worked example below). The defect is that they use different *methods*, and that the section reads a region neither face defines.
3. **Instance 1 is a method defect as well as an extent defect.** `decide_stance` accepts radii 0.9ε apart and axes 0.9ε apart, each alone. Some point is then 1.8ε off, so "one surface" is false. ε is a pointwise length (`[intrinsic.epsilon]`), so the summed displacement is right at any extent.
4. **Not all of the "ten doors" read the same pair.**
   - `sectors::section_span` cuts one face by an auxiliary plane through a sector's divider and the face's normal. That is not a pair of the operands' surfaces. It is its own question over its own run, and should stay.
   - `fan`'s call (`cone_apex_plane_section`) passes the apex itself as the plane's origin, so it asks which rulings leave a vertex.
5. **The needle is not an extent problem** (likely).
   - The certificate's `cone_plane` never reads the apex offset. It says "one component, and it winds round the cone", which holds whether the section is a point or a tiny loop. The value says "a touch at the apex" and omits the winding.
   - Two readers want different facts about one pose, and the value drops one of them.

## Proposed text

`[one-way.readings]`, after "**One**":

> **Over what.** A fact about a pair is read over the region its answer is used over, built from the covers of the cells that use it, and never from where a reader happens to stand. A claim about points may be asked over any region, by its one reading: where it holds of every point of a region it holds on each part. A choice that a result is built from (which curve stands for a section, how many pieces it has) is made once for the pair in an operation, over everywhere the pair's faces can meet, and is held. A reader that uses less takes the part it uses and does not choose again. So whether two faces are on one surface is read over both faces, and their section over their meet.

"An outcome … decides no pose of its own" (agent-written, PR 5083, approved by Ev) needs a clarification. The section still asks whether the surfaces coincide, through the same coincidence reading the glue uses, over its own region.

C5, in place of "In the band it escalates":

> Where the answer decides which cells there are, the band refuses. Where it only decides which form stands for a curve, the band takes the exact curve.

- This applies `[verdicts.consumers]` (PRs 5113 and 5186, both answered by Ev). C5 currently contradicts it.
- The "escalates" wording dates from the README shortening of 2026-12-23. I did not trace older wording.

## What the final state looks like

**Two cylinders (and spheres).**
- `decide_stance` stops deciding coincidence by radii and then axes. It calls the carrier reading's displacement bound over the pair's region, as tori already share `tori_coincide`.
- At 0.9ε and 0.9ε both readers say undecided.

*Worked example (by hand), ε = 1e-9.* Two rods of equal radius, 1 m long, tilted 2e-8 rad, overlap end to end by 2 cm with their axes crossing mid-overlap.

| Question | Region | Farthest point | Answer |
|---|---|---|---|
| Is there a section curve? | the 2 cm meet | about 0.2ε | none: within ε throughout |
| Can the faces share a record? | both faces | about 20ε | no |

- Both are true, so the pair refuses typed, saying the faces agree where they meet and part elsewhere.
- Today the first answer also depends on the rest of the operation. If the operands overlap for a metre elsewhere, the lever grows and the same pair reads as crossing. That breaks `[intrinsic.contingent]`.

**Plane × cone.**
- The table holds one choice over the pair's region (PR 10628's build). These read it: the join, the certificate, the plane wall's chord (`chord_join::section_case`) and the fan's rulings at an apex node.
- `pair_at_the_face`, `face_line_pair` and `held_off_the_value`'s second reading go, as PR 10628 already says. The chord's base-vertex lever goes too; PR 10628 left that open.
- The value lists the apex touch with its winding about the cone, so the certificate can read the held section and the needle still builds.
- **Question 2 matters here.** Take half-angle 45°, D = 1e-3 (the sine-difference that separates ellipse from hyperbola), ε = 1e-6, and a frustum face 0.5 to 1 from the apex. I computed how far the line pair stands from the true section:

| Plane's distance from the virtual apex | Line pair's error on the face | Today, read over the face | Proposed |
|---|---|---|---|
| 0.02ε | 0.45ε | lines | lines |
| 0.1ε | 2.2ε | refuses (`ApexStandOff`) | the exact hyperbola |
| 0.5ε | 11ε | hyperbola | hyperbola |

  - The middle row refuses over a choice of formula, though the hyperbola is exact there.
  - Where a face *does* reach the apex, whether the section crosses itself there is structural, and the band still refuses.
  - This needs the hyperbola to have a carrier in the Boolean (PR 10418, open). Until then it is a *Not yet*.

**Split, offset and face replacement.** The same rule holds: one choice per pair per operation.
- Split: the pair is the cutting plane and each surface record, over all faces on that record. Two chords on one section can then no longer pick different curves from different base vertices.
- Offset and replace: the pair's region is where its shared edges run. An edge's new ends depend on the choice, so today's re-read (`pair_over_its_span`) is legitimate as "propose, then confirm over the final region". It should confirm per pair, not per edge (likely; I did not trace a case with two edges on one pair).

**At rest.** The choice is already stored as the edge's description. Certifying it is a claim over that edge, so an edge-sized extent is right there.

**Import.**
- "One record" is the same claim: every point of each face within ε_in of the other's record. "Each face against the other" is the definition; the kernel's enclosing ball is only a looser bound on it.
- Import should call the kernel's reading, with its own regions and the file's band.
- Two cones with opposite axes: on the kernel's double cone they are one locus, so the shared reading says one, and facing is a separate question. This depends on fork 2 (likely).

**The pierce** (`vtxfac::one_carrier`). A claim over both faces, so it reads the pair door. Unit A is unaffected and can go now.

**Census against merge, in band.** Not about extent. What each consumer does with "undecided" is PR 10863's question.

**What stays possible that should not.** A sibling face near the apex can make the shared choice undecided for a face far from it. Question 2 removes most of these. The rest is the price of one description per pair, accepted in PR 10628.

**Reversible?** The text, yes. The build is a deletion of second readings, so reversing it means adding them back.

## Alternatives, and why each lost

1. **One extent for everything (all faces on both records).** Simplest to state. It puts the virtual apex back into the section, and refuses a glue because of a far face the glue does not move, which PR 6511 corrected.
2. **One extent for everything (the faces' meet).** It would glue the two rods above, moving one face about 20ε at its far end, against `[coincidence.door]`.
3. **Every reader at its own extent, through one shared function.** The strongest alternative, and right for claims. For choices it leaves today's state: one section, a line pair on one face and a hyperbola on its neighbour, both correct to ε, and edges on one pair with two descriptions.
4. **Key the section by face pair.** Same failure at the edge between two faces on one surface. Rejected in PR 10628.
5. **Store the pose as numbers only and let consumers classify.** This is 3 with the classification moved into every consumer, against "every consumer reads it".
6. **Add no general rule and just finish PR 10628's build.** Coherent, and it fixes most of instance 2. It lost because the split, offset, import and cylinder readers have no text that reaches them, and because the pages would still disagree on what "coincident" is read over.

## For the orchestrator

- **Order of work.** Unit A now. Unit D (plane × cone) is mostly PR 10628's build, already on `work/sectcone/the-plane-cone-value-reads-a-virtual-apex-pair-over-the-region-not-the-face.md`; agree with SECTCONE who owns the chord and fan readers. Unit B (cylinder, sphere) waits on PR 7948. Unit C (import) follows B.
- **PR 7948 and its stack fit this.** They give the claims their types (`AllZero`, `SomeNonzero`). PR 9767 rebuilt the face-pair door on them, but it merged into `oneround/ev-definite-sign`, not main. Cite those names in the `[ev]` PR only with a definition.
- **PR 10628's row should record** that the region must be read as a cover (a cone's window along its axis), not as its ball: PR 9603's log says `route_pose` turns a row red when it reads the ball.
- **Errors in the brief and rows:**
  - It treats the extent as unruled, and cites neither PR 8582 nor PR 10628, though the sectcone row it points to is PR 10628's build row.
  - The census counts `sectors` as a reader of the pair's pose; it is not one.
- **Not checked.** Nothing was compiled or run. The rods and the needle are from reading; the plane × cone numbers are from my own script. I did not check how many poses change outcome under question 2, whether the offset region can be built per pair, or the near-parabola band (ellipse or hyperbola undecided), which I leave refusing.
- **No defects filed.** The cylinder's each-datum-alone test is already on `carrier-coincidence-is-decided-by-seven-readings`; I would add there that it can say "one surface" at 1.8ε.