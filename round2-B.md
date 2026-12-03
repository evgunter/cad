## For Ev

**Recommendation: build the pencil product. Certifying the lens needs an amendment to the embedding clause, so it is your decision.** I am going back on both of my round-1 positions. Confidence: *likely* on the mechanism, *sure* that the clause as written refuses the lens.

**Terms:**
- **Lens:** two faces of one solid, one from each of two equal cylinders with meeting axes. Both lie between the same two shared arcs and are tangent at the node `V`.
- **κ:** the rate at which the gap between the two faces grows away from `V`. At distance `r` the gap is `κr²/2`.
- **Pencil product:** on one cylinder's face, the other cylinder's equation equals the product of the two arcs' planes, up to a residual `R` that is checked to be within the band. Each plane cuts across the face at `V`, so each factor's sign is a first-order reading the module already makes.
- **Second-derivative rule:** the other design. It reads the other cylinder's equation as zero on both arcs, then reads its sign from a strictly signed second derivative across the lens.

### 1. Ratified text: certifying the lens is an amendment

These words in DESIGN's embedding clause decide it:

> "It reads both through the angle between the two faces … levered as every angle is at the reach of the geometry it governs ([tolerance.epsilon]): how far the narrower face runs out from what they share to where it first ends … That run times the angle's sine … passes by more than the band. … A reading inside the band refuses as ambiguous, never as Holds or Violated."

- **The lever is defined in the clause itself.** The colon after "[tolerance.epsilon]" makes the lever this clause's own: the **run**, meaning how far the narrower face runs out to where it first ends. `[tolerance.epsilon]`'s "1/κ_rel for tangency" says what lever a tangency predicate in general may use. This clause has already chosen its lever, so that phrase does not override it.
- **The clause measures a sine, not a sagitta.** At `V` the angle between the faces is zero, so run times sine is zero, however long the run. A sagitta (`κ·run²/2`) is a different quantity from "run times the angle's sine". Reading one where the clause names the other is new text.
- **So the clause, as written, requires refusing the lens.** Its last sentence quoted above says what happens to a zero reading: it refuses as ambiguous.

So certifying the lens needs a sentence added to the clause. It would say that at a point where the faces are tangent, the parting is the sagitta at the run, and that a ball of radius about √(band/κ) about that point is conceded. That changes what "embedded" certifies, so it is yours.

The other designer's argument answers my round-1 argument. I had read `[tolerance.epsilon]`'s general rule as covering the case, but this clause's own definition of the lever comes first. My round-0 conclusion stands, on this clause rather than the finished-body sentence I quoted then.

### 2. Mechanism: the pencil now, the second-derivative rule when a witness exists

**My residual objection is not real.** I withdraw it.
- The pencil decides the residual `R` to within the band over the face's image.
- Rounding in an f64 pose puts `R` near 1e-16, far below the band of 1e-9.
- So the pencil concedes only where |planes' product| ≤ band: the same √(band/κ) ball, plus the ordinary thin strips along the arcs.
- The second-derivative rule reads its zeros on the arcs to within the band, so it concedes the same region.
- Neither design concedes more than the other. *Likely.*

**Reach without a witness against fewer new parts:**
- **The pencil wins on new parts.** It needs no new `Zero` variant, no new presentation and no new sign rule. It needs no second derivatives of the chart, which do not exist for any surface kind today. It reads no zeros by value. It reads first order evenly through `V`, because each factor plane cuts across the face there.
- **The second-derivative rule wins on reach.** It also covers internally tangent cylinders with offset axes and a plane against a torus saddle. The corpus has no witness for either, and the 280 refused asks are all equal cylinders with meeting axes. "Don't build for an imagined case" decides it.
- **The pencil reaches as far as the cases that exist.** That is:
  - equal cylinders with meeting axes;
  - quadric pairs tangent to one common sphere (mitres, reducers);
  - by the same reading with one plane squared, quadric pairs tangent along a whole conic: the wedge-0 edges refused today.

**Build:**
- the pencil arm, with the amendment above;
- for every other tangency at a vertex, `Uncertified { shared: Vertex(V), arm: SecondOrder }`, replacing today's misleading "unread corner";
- the second-derivative rule later, as a second arm, when a witness appears.

**If you decline the amendment,** the remainder lands alone: the lens refuses `SecondOrder`, and the 280 asks stay refused at the gate. That includes coping an equal tube, so it costs a common cut.

## For the orchestrator

- **What moved me:** reading the clause in full rather than `[tolerance.epsilon]` alone. Its lever is defined in place, it measures a sine, and its "inside the band refuses" sentence is decisive. On the residual, the other designer is right: the pencil decides `R` at the band, so f64 rounding does not widen anything.
- **Settled on both sides now:**
  - the √(band/κ) ball;
  - the `SecondOrder`-at-vertex refusal as the remainder;
  - one carrier signing the other face is enough (the brief's signed sum over-asks);
  - "unequal radii" in the brief: meeting axes give no node.
- **For the unit:**
  - The cone's carrier in `Psi` is not quadratic; the pencil needs its quadratic form, restricted to one nappe.
  - `turn_read` must hold for each arc.
  - Separator 1 runs only under `two && creased`, so check tier 3's classes on the node arcs first. The possible defect with end stations is still one row.
  - The robustness gap in `parts`'s doc, which covers turns about the shared cell but not a carrier moved by ε, still needs one sentence; it belongs with the amendment PR.
- **Not built or measured** this round.
