# Revolve walls: a form chosen on a Zero carries that Zero as a premise of any proof

## Recommendation (rule: likely; means: a lean)

**When the kernel picks a surface's form because some quantity δ read zero, the surface carries "δ = 0" as a premise. The coincidence door calls a coincidence structural only if every such premise it used is itself zero as a polynomial in the variables.** For a cylinder wall, δ is the difference of the leg's two radii.

- **The door's answer.** A bore whose ends read `bore` and `bore2` is unproven in both orders. A bore whose two ends read one variable still proves.
- **What the user is told.** Nothing about the two ends agreeing on its own. When another cell's coincidence relies on it, that row's finding names the wall's two ends first, with the edit ("read one Length at both ends of this wall"). δ is often a difference of two variables, so `one_variable` can offer that edit exactly. Once the premises prove, the radii's own one-variable edit no longer needs withholding.
- **Lane choice or coincidence?** It is a **lane choice**: cylinder and cone give the same cells, and no two cells become one. It stays off the door's record. The missing half of the rule is that a lane choice may be silent only because the form keeps what it dropped.

**Why it is right.** A proof conditional on a decision read Positive or Negative still holds nearby. A proof conditional on a Zero holds only on the thin set where that Zero happens, which is the agreement the lint exists to question. Such a Zero must therefore be reported at the door, or be an identity. Today a lane choice's Zero is neither.

It follows from [intent.checked] and [intent.structural], and from [one-way]: the premise lives where the form was chosen, not in a second description at the door.

## Premise check

1. **The ratified text permits the false proof.** [coincidence.structural] promises "a theorem for every value at which the construction takes the decisions it took here (E12)". Moving `bore2` changes the `LineRadial` decision, so "structural" is correct by that sentence. The text is part of the defect. (sure)
2. **The tracker's first "done when" does not do what it says.** Making the classification a door row leaves the bore's row proving, because nothing links the two. (sure, by reading `prove_row`)
3. **Its second one is insufficient, and I measured this.** See alternative B. (sure)
4. **A second false "structural" is pinned as correct today.** In `a_bushing_stacked_on_its_own_axis_glues_its_walls`, the bore's two ends are two literals (`corpus/axis_projection.rs`), so two variables. The two bore rows are pinned `CarrierVerdict`. Move one literal and the bore tapers; the copy slid 1 m up the axis is then a different cone. Same wall read twice is no defence, because the slide is a symmetry only of the cylinder. (sure from source; I did not build the moved document)

## Ratified text to change

**Provenance**
- The E12 clause is agent-written (PR 4322; Ev: "sounds great!"). It was restated for E12 in `[ev]` PR 7003.
- The lane-choice principle came from `[ev]` PR 5113, where Ev asked for a general principle and agents wrote it. The version I read there gives "it inferred no structure" as the reason for recording nothing. It does not consider a later proof reading the form.

**Edits**
- **[coincidence.structural]**, after "(E12)": "Such a theorem may rest on a decision that read a definite sign, which holds nearby too. It may rest on a Zero only where that Zero is itself an identity, or is recorded at the door, whose own finding then speaks for it."
- **[verdicts.consumers]**, at "A lane choice records nothing": add "so the form it picks carries the Zero it was picked on, and what is proved through the form is proved only where that Zero is an identity."
- **[coincidence.door]**: its lane-choice sentence stands, with a pointer to the clause above. The two sentences then stop pulling apart: recorded Zeros answer at the door, unrecorded ones answer through the form.
- **ERROR-DESIGN E12 does not change.** A parameter-box study asks what holds where this body exists, so its conditional theorem is right. The lint asks whether the agreement survives an edit. The two readers need different strengths, and the current text gives them one.

## Means (easy to change; the builder's to settle)

- **Lean: the premise travels in the value.**
  - A symbolic node marks "this value, given δ read Zero". It is transparent to the arithmetic and to E12.
  - The door collects the premises reachable from the row's margin **and** from both cells' carriers, and discharges each. Reading the carriers matters because equal terms can cancel in the margin.
  - Values computed from the wall later (a section circle, a fused vertex) inherit the premise.
- **Simpler alternative:** store the decision on the surface record and join it to the verdict's margin (`Pending::Both` already joins two Zeros). It misses values derived from the wall, such as fused-vertex rows.
- **What retires:** the rim check in `one_cylinder` (`rim_radii`). It is a second description of this premise at the door. It works only for cylinders still bounded by their rim circles, and the kernel verdict accepted beside it bypasses it.
- **Known loss:** two walls that really are one cone in every member, but were read as cylinders, come out unproven unless the first rung proves them. That errs toward a finding.

## Alternatives

**A. The premise rule above.** Chosen.

**B. Make the radius expression contain both ends** (the tracker's "`Sym` carrier carries both ends").
- I built `radius = r_a + p·(r_b − r_a)`, with `p` a *place* (geom-core README DL5.2: a number the code chose, unknown to the identity test, here 0). It applied only where the difference is not provably zero.
- Ran `coincidence_door`: 47 passed, 3 failed.
  - The split bore turned unproven, which is the wanted flip of its pin; `one_radius` still proves.
  - The bushing's two bore rows **still proved**: both copies carry the same `p`, so it cancels.
  - That bushing test and `two_copies_on_one_axis_glue_their_walls_on_one_axis` failed because recourses on several fused-vertex rows worsened from `OneConstruction` to `Assert` or `Budget`.
- A mean of the two radii fails the same way.
- Loses: it is unsound for a moved copy and it degrades the advice.

**C. Record the classification as a door row**, reported by the lint.
- Coherent in one form: the bore's row stays "structural, given the wall is a cylinder", and a separate finding says the wall is a cylinder only at these values. Pro: one finding at the cause, with the exact edit.
- Loses:
  - It fires with no coincidence in sight. Each leg of a literal rectangular ring compares two literals, so four findings per ring.
  - An extruded rectangle has the same agreement of coordinates and would report nothing. The finding would reflect our surface catalogue, not the user's model.
  - No assertion could quiet it, and it names one cell where a coincidence names two.
- Ev could prefer it on a broad reading of [intent.checked] ("where the kernel decides something from values…"). That is the real choice to put to Ev.

**D. Fix it at the door only** (refuse the kernel verdict on cylinders unless the rims agree).
- Loses: another hand-written construction fact at the door, the subject of `the-coincidence-doors-construction-facts-have-no-one-source`. It leaves planes and spheres wrong, and it fails once a boolean cuts the rims away.

**E. One surface kind covering cylinder, cone and annulus**, so nothing is chosen.
- Loses: every reader wanting a closed form would make the same choice and need this same rule. A near-cylinder's apex is also arbitrarily far away.

**F. Leave it.** Not coherent: the lint certifies something false.

**Reversibility.** A moves findings and never a body. Going from A to C later only adds a row.

## Worked example

Bore from `(bore, 0)` to `(bore2, 1)`, both 0.5 m, on a shaft of radius `bore`.
- **Today:** `bore − bore` is zero, so "structural" and silence. With the ends swapped it is unproven.
- **Under A:** the margin is zero, but the premise `bore2 − bore` is not. Unproven either way: "the bore is a cylinder only at the current values; read one Length at both its ends". After that edit it proves.

## The class: where else a form is chosen on a Zero

By reading, not an exhaustive census.

| Site | What is dropped | Status |
|---|---|---|
| `LineRadial` → cylinder | radial difference | this issue |
| `LineAxial` → plane annulus | axial difference; the plane stands at the first end | same hole (sure of the code; likely that a false proof is reachable). `prove_row` withholds the one-variable edit only where a cylinder component is left, so for planes it may already offer an edit that proves through the hole. Check this first. |
| `ArcCenter` → sphere | centre's distance from the axis; the centre is projected onto it | same hole, same confidence |
| `sheet_major`, horn torus | `R − r`; takes `R = r` | same pattern |
| Extrude along a vector, arc wall | the lean; the cylinder keeps the sketch normal, while line walls do keep the lean | same pattern; I found no editor-core caller |
| Stored arc read straight → line (`profile/src/seg.rs`) | the bulge | same pattern; reachability not checked |
| Run collapse onto its first member's carrier | the later members' miss | changes cells, so a structural act; `a-profile-junction-row…` says no document reaches it |
| Half-turn caps, one plane at θ = π | `θ − π` | structural act; the kernel records it but the lint never sees it |

- **`a-sweeps-result-cell-row…` becomes a dependency.** A proof may rest on a recorded Zero only if that record reaches the lint, and the half-turn caps' record does not. The row is also stale: it names `RevolvedKind::Partial::coplanar_caps`, and the row now sits in `closing_merge.caps`.
- **`…no-one-source`:** A removes one side-channel fact (the rims) and adds none.

## For the orchestrator

- **The one question for Ev:** "May the lint call a coincidence structural when the proof relies on another agreement that holds only at the current values and that nothing reports?" Recommended answer: no. Put C as the alternative.
- **Pins that should change:** `a_wall_whose_two_ends_are_two_variables_is_not_one_radius` (unproven in both orders) and the bushing's two bore rows. Expect other literal-typed revolves to gain findings. I ran only `coincidence_door`, not the corpus.
- **Not verified:** A itself is not built. I read no false proof off a plane or sphere wall. I did not measure the door's time (the 403 s run has no baseline).
- **Possible separate defect (unsure, not filed):** the cylinder's radius at a dual carries only the first end's tangent. A derivative of volume by `bore2` may read 0 where the true value is half the total. Worth a row under the dual lane after a check.
- **Not a defect:** the revolve refuses an in-band radial difference instead of building a cone. [verdicts.consumers] allows that while the general lane is unwritten, and the refusal already offers only the lever, no tolerance.
- **State:** worktree and build target removed; nothing committed. The run's log is `/root/.local/share/cad-work/coincide-dr-1/run.log`.

