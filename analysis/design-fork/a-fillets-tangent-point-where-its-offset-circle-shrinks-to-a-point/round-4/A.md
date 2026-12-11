## For Ev

**Recommendation (likely, unchanged from round 3): a tangent joint's place along its leg is promised only to the stretch where the fillet and the leg agree within ε.** Fit and reach read the fillet's centre. ρ refuses only within its own band. There is no band on ρ at the rounding reach. Two of the three reports recommend this; one recommends that the place is held like any vertex's.

Terms:
- **ρ** = R − σ·τ·r, a circular leg's signed offset radius.
- **P** is the fillet centre and **O** the leg's centre.
- The **joint** is the stored tangent point, O pushed out along P − O to the carrier.
- The **slide** Δ is how far the joint moves along the leg per rounding of P. Measured: about 1.4e-15·scale·R/|ρ|.
- The **stretch** W = √(8rRε/|ρ|) is the length over which the fillet and the leg lie within ε of each other.
- The **rounding reach** is `Tolerance::rounding_reach`, charged at the whole session box.

**1. What I weighed this round**
- **Loft and skin pairing.** This is the strongest point against my state, and I accept part of it.
- Sections pair segment by segment by index (`sweep` `skin::check_shapes`; `loft.rs`, "Correspondence"). The wall between paired segments is fixed by where each one ends.
- A slid joint therefore moves the wall at **first order** in Δ, not at s²·|ρ|/(2rR). One report says first order; the other says "a fraction of Δ where sections twist". Reasoned, not measured, both are right: the motion is Δ times how much the paired segments differ. It is zero for a loft between parallel copies and up to Δ for strongly dissimilar sections.
- So under my state the slide reaches a downstream point set. It does so only through Δ, and only in the window below.
- **A body against a copy built at other coordinates.** Over the stretch W the fillet face and the leg face are within ε of each other whichever way you rule, so face against face is already in the band. What differs is the seam vertex: one vertex if within ε, an escalation in the band, a sliver edge of length Δ beyond it.
- Under the band state the seams line up. That is real, but it only arises for two independent constructions. A rigid copy (pattern, mirror) transforms the stored joint; it does not solve it again.
- **"One promise for every vertex."** This is the band state's true virtue: no new sentence. But even that state holds the joint to the headroom, (K−1)·ε, not to ε.
- **"Where what is decided is singular at that pose and no re-posing removes it"** (geom-core README, "Float rounding").
- Every decision that reads the joint today can be re-posed to read the centre.
- Loft consumes the joint; it decides nothing on it. So the ratified rule does not call for the band, and adopting the band means extending that rule from what is decided to what is stored. That is a second change to ratified text, which the band side has not counted.
- **The window against the band's width (this decides it for me).** The slide passes ε only when |ρ| < Δ-coefficient·scale·R/ε:

| ε | slide passes ε only below (unit scene) | band refuses below |
|---|---|---|
| 1e-9 | 1.4e-6·R | 2e-4·R |
| 1e-12 | 1.4e-3·R | 0.2·R |

- The band is about 140 times wider than the region it protects, at every ε, because it charges the box rather than the scene.
- A band read at the scene's scale would be kinder. It would also have to read the computing frame's coordinates, which `[placement.frame]` makes a function of the inputs. Whether that removes the frame objection depends on whether `profile` computes a fillet in a frame local to the corner, which I have not checked.

**2. My round-3 argument: answered in part.** The downstream readers are as I listed them. The loft row is first order, as one report says, and I had it too weak. That argument was never that the slide reaches nothing. It was that the band's price buys protection for a window about 140 times narrower than what the band refuses. Neither report contests those numbers.

**3. The decision, as I would put it to you**

**The sentence, in DESIGN `[placement.frame]`, after "the body up to that rigid map":**
- **Stretch (recommended):** "A vertex where two of the body's curves meet tangentially is the same to ε across those curves, and along them to the stretch over which they agree within ε."
- **Band:** "Every vertex, a tangent joint included, is within ε of where it should be and the same in any frame outside the sliver band." This needs a second edit: "Float rounding" must extend the rounding-reach rule from what is decided to what is stored and consumed.

**What each makes true**
- **Stretch:**
- Every fillet with ρ decided nonzero builds.
- Every decision is well conditioned, and no verdict of the fillet door differs between frames outside the band.
- The loop is right to ulps.
- It newly builds the outgoing leg's small ρ. Measured today: 143 of 150 refuse at ρ = 1e-5. With `Circles` all 150 build down to 1e-6.
- **Band:**
- Every vertex is frame-stable to the headroom: about 0.02·ε in a unit scene, (K−1)·ε at most in a box-sized one.
- Loft walls through such sections are frame-stable.
- Fit stays in metres along the leg, as today.

**What each costs**
- **Stretch:**
- The joint differs between frames by Δ. Measured, unit scene: 7.7e-12 at ρ = 1e-4 and 1.2e-8 (12ε at ε = 1e-9) at ρ = 1e-7. That is less than today's 2.7e-8 at ρ = 1e-4.
- Seam edges, STEP vertices, dimensions to a `ProfileVertexRef`, and loft walls (scaled by section mismatch) carry Δ. All exceed ε only in the window in the table.
- The fit window along a nested leg widens to Kε·R/|ρ|: double today's at r = 0.5R, ten times at 0.9R, a thousand times at 0.999R. Every run it drops lies within ε of the fillet's own circle.
- **Band:**
- Refuses fillets whose loop is right to ulps: |R − r| < 2e-4·R at ε = 1e-9, 0.02·R at 1e-11, 0.2·R at 1e-12. At the least admissible ε it refuses every nested fillet.
- It newly applies to the incoming leg and to line × arc.
- The price is the same for a 1 cm part as for a 1 km one.

**Both:**
- The centre is placed by geom-core's `Circles`.
- `LEVER_ULPS`, its tripwire and `FilletOffsetLeverTooShort` go.
- ρ is classified once on every circular leg, and a ρ within its band refuses.
- A Zero fit lands the arc on the authored anchor.
- Either is reversible: stretch → band adds one decision; band → stretch removes it and re-poses fit.

**Facts the reports still state differently**
- *Whether a following fillet on the same leg inherits the slide.* One report says the next verb reads the stored joint as the leg's end. I found the arc-pending door (`resolve_arc_pending_ray_arrival`) anchoring its incoming side at the authored `arc.anchor`. Also, an arc leg cannot leave from a bound arrival (`order::arc_leg_leaves_no_bound_arrival`), so the leg piece runs along its carrier to the anchor. I read only that door, so this is open.
- *How a loft's wall moves.* First order in Δ, times the mismatch between the paired segments, as reasoned above. Unmeasured.
- *Whether reach is spelled at the setback or at the centre.* The signs are identical. Spelling it at the centre is cleaner.
- *The flattening read* (a fillet arc whose sagitta is near ε, |ρ| within a decade of the band at ε = 1e-12): unmeasured. It is moot under the band.

**Confidence:**
- The stretch state: likely.
- The window and band numbers: sure, as arithmetic on the measured coefficient.
- The loft at first order: likely.

## For the orchestrator

- **Nothing run this round.** The measurement that would settle the loft disagreement is a nested-fillet section (ρ = 1e-7, ε = 1e-9) lofted against a dissimilar partner and against a parallel copy, each in two frames, measuring the walls' pointwise difference. I did not take it: building a loft probe through the build slot was more than this round warranted. The sign of the ruling does not hinge on it, only the loft row's wording.
- **The following-fillet question** is settled by reading the `ArrivalKind::Continues` path (`bound_run_out`, `emit_fillet_in`), which I have not done fully.
- **Unverified:** whether `profile` computes in a corner-local frame. If it does, "scale" is the part's own size and a scene-read band would be frame-independent. That would open a third state: a band at scene scale, about 140 times narrower than the box band. No report has weighed it.
- **Provenance:** one report traces `[placement.frame]` to commit de87a9fd39 ("FORK-S3P final"), likely Ev's ruling. The sentence proposed here adds to that clause; it does not change it.
- **To file under either ruling:** the second lever (offset carriers crossing near tangency), alongside `work/profile/a-line-arc-near-tangent-crossing-resolves-coarser-than-eps.md`.
- No files were written, and `/home/user/cad` is untouched.
