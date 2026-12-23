# Split-wall fork, round 2 — designer A

Read-only again; nothing was run. B moved me on three points; one question of wording remains for Ev.

## 1. Recommendation now, as a final state

The split asks two questions of a face at a vertex on the plane, each asked only by the reader that acts on it. Tangency at the vertex is no longer a verdict.

1. **In the plane, any kind of face.** `AllZero` of the face's region against the plane: the face goes with its material. The "is it a plane" branch goes.
2. **Held to one side.** Every point of the face's region is within the band of the closed side S of the plane.
   - It is a claim over the whole face, proved over its cover.
   - Rule (b) asks it of each flanking face, at an On entry with no corner to read and both neighbours on S.
   - Held to S: the entry goes to S.
   - A known point across from S: refused, the readings disagree.
   - Neither: refused in band.
3. **Knife edge.** A wedge of its own at the vertex, asked only of a wall whose material is outside it. It is the reading tier 3 would make of the edge the cut would leave. Zero refuses `KnifeEdge`; in band refuses; past the band, silent.
4. **Otherwise the split says nothing of the face.** A crossing wall owes no claim.

These go: `TangentAtVertex`, `RulingGraze`, `Graze`, the tilt arm of `ClearFace`, rule (a)'s `Margin::sagitta` and `bends_into_material`, and rule (b)'s "opposite S" default. The apex has no reading of its own.

It is written as a new section of `crates/topo/README.md`, plus one edit to the claims in `crates/geom-core/README.md`. Both wait for Ev.

## 2. What in B's report moved me, and what did not

**Moved:**
- **The knife edge is a wedge, not the one-sided claim with material across.**
  - Mine is a sufficient case only. One-sided with material across gives a parting of `−½κs²`, which is Zero.
  - The converse fails. A long hole with an axial tilt δ, Zero at the radius and past the band at the far end, is not one-sided. My rule would cut it and leave a wedge of angle δ whose greatest parting is about `δ²/2κ`, which tier 3 would then refuse.
  - So the refusal belongs to the wedge.
- **Rule (b)'s default goes.**
  - B's argument: a face crossing at the entry puts its neighbours on opposite sides.
  - I checked it on the long tilted cylinder. The ruling's rate δ levered at its reach of 100 is past the band, so the ruling is not On and the bounds decide. My round-1 account of that pose, that the default cuts it, was wrong.
  - What is left for the default is a turn about the ruling between roughly ε and √(2ε), with both rims read to S. That is a sliver inside the tolerance, and nobody writes it naturally.
  - An underived act loses to a refusal under fail-loud.
- **A crossing wall owes no claim.** This follows once the default goes: nothing acts on "clear". A known point across only names the refusal.
- **A curved face wholly within the band goes with its material.** The act needs the claim, not the kind. My round-1 refusal was a guess about later stages, not a reason. If a later stage cannot carry such a face, it refuses there by name. The implementer should check `finish.rs`; I did not.
- **The bend is the stored sense bit** on cylinders and cones. It is the same conclusion as mine by a shorter route.

**Not moved:**
- **B's knife-edge lever, `folded_lever_arm`.** The fact you sent replaces it. Tier 3 item 3 now classes a wedge by the greatest parting over the narrower run, `max over 0≤s≤R of (sin θ·s − ½|κ_rel|·s²)`. The split's knife edge should be that same reading, so the split refuses exactly what tier 3 would refuse of the result.
  - `rules.rs::edge_wedge` still calls `folded_lever_arm` in the tree. It should follow.
  - What R is before the cut exists (I assume the face's reach along the contact) is `unsure`, for both of us.
- **Dropping the coarse proof.** I keep it as a second means of proving "held to one side": on a carrier that lies on one side of its tangent planes, the tilt at the vertex times the cover's far distance, decided Zero.
  - The lever page allows it: "either proves a claim about every point".
  - Without it, a cylinder wall bounded by a spline edge, whose cover is a loose net, newly refuses at a tangent split.
  - It is a means, not a question for Ev.
- **The join.** I yield to B. It keeps reading the section's class; what that class claims is geom-core's Open item, and this fork should not settle it.

## 3. My earlier arguments

- **Readers act over the whole face, so the claim is over the face's region.** Stands for the side. Corrected for the knife edge, which acts on a wedge.
- **Today's tilt-times-reach is a sound coarse proof on convex carriers.** Stands, as a means.
- **The bend is side times sense.** Answered more simply: the sense bit alone, asked only of a wall with material outside.
- **The claim reads a saddle (a torus) correctly where the germ cannot.** Stands. B agrees a bend reading would return only if such a wall is admitted.
- **The join should read the reduction's claim.** Withdrawn; see above.
- **A small patch should refuse.** Withdrawn; see above.

## 4. What still separates us: one question for Ev

**Is "held to one side" a named fourth claim on the signed stand-off, or `AllZero` measured from a closed half-space?**

Both of us want a type of its own that holds its side, so the code is the same either way. The difference is the ratified sentence.

I lean towards the named claim, for two reasons:
- **It needs no new kind of carrier.** It is a statement about the sign of the stand-off the page already defines, so it serves every carrier with a signed range (plane, sphere, cylinder, cone, torus). A half-space exists only for a plane. The other fork needs the same claim over part of an edge, where the thing held against may not be a plane.
- **Its relations to the other three stay on one function.** `AllZero` proves it on both sides, `AllNonzero` on S proves it on S, and a `SomeNonzero` across refutes it. With a half-space, each of those becomes a statement between two carriers.

B's case is that the half-space is the smaller edit: one word in the list of what a stand-off is measured from, and no fourth name.

- If Ev says "named claim", it goes in `geom_brep::claim` beside the three, generic over the reach, and both forks use it.
- If Ev says "half-space", the same type is documented as an `AllZero` and the list in "A verdict over the extent" gains the half-space.

## The points you asked to be settled

| Point | Answer | Confidence |
|---|---|---|
| Fourth claim or half-space | Named fourth claim; Ev's ruling on the wording | likely |
| Knife edge | A wedge of its own at the vertex, levered as tier 3's edge-wedge check now is | likely; R before the cut is unsure |
| Rule (b)'s "opposite S" default | Goes; refusal in its place | likely |
| A crossing wall | Owes no claim | likely |
| A curved face wholly within the band | Goes with its material | likely; later stages unchecked |

## For the orchestrator

- **New refusals to count before specifying:** bodies that reached the default, and hole or pit poses whose knife-edge verdict moves with the new lever. B's list; I agree with it.
- **A defect B found that I agree with:** `apply_rule_a` lets the last sector win where two whole-face acts give one entry different sides. It should refuse. Not filed.
- **Memory:** nothing used, nothing new worth saving.

