## For Ev

**Recommendation (likely): treat the near-tangent crossing like `least_turn`.** When the two offset curves that place a fillet's centre cross nearly tangent, the crossing angle magnifies the rounding of the inputs into the centre's place. Where that magnified rounding would exceed the band's headroom (K−1)·ε, the tangency pose's band reaches that far and the fillet refuses, typed. Past that band, the centre, joints and fit are as already recommended. **My recommendation on the joint does not change.** The sentence the `[ev]` PR tells you about the newly refusing class is wrong and needs replacing (corrected text at the end).

Terms:
- **ρ** is a circular leg's offset radius, so the fillet centre P is |ρ| from that leg's centre O. An offset line is the straight leg moved by r.
- **g** is the clearance of the two offset curves, the margin the `fillet_offset_*` gates decide. The curves cross for g definite, and are decided tangent within the band.
- The **crossing lever** is √(ρ/g). The offset curves cross at an angle of about √(g/ρ), so a rounding of g (or of the inputs) moves P along the lens by about that rounding times √(ρ/g)/2.
- The **rounding reach** is `Tolerance::rounding_reach`, the one door, charged at the session box.

**Premise check: the problem is the crossing, and it differs in kind from the joint.**
- The joint's slide moves a vertex along a stretch where the fillet and the leg are one curve at ε. It costs no shape, which is why I hold that it is promised only to that stretch.
- The centre's slide along the lens is different: **it moves the whole fillet arc**. The built circle is still tangent to both carriers, to rounding, but it is a different circle. The review's "the loop's shape is right" holds only in that sense. Against the exact fillet of the same inputs, the loop is off by the centre's error: 590 to 32,000 ε at r = ρ = 30, ε = 1e-12, g = 3Kε to 300Kε.
- No re-posing removes it. Each frame's own f64 inputs already differ by u·s (s the scene's magnitude), and their exact centres differ by u·s·√(ρ/g). `Circles` already places the crossing from the decided clearances, so the formula is not where the error comes from.
- This is exactly the case "Float rounding" names: "where what is decided is singular at that pose and no re-posing removes it, the pose's band also reaches as far as the quotient's lever passes the run's rounding reach". The pose is the offset curves' tangency. What is singular is the place of everything built from the centre. The deleted lever gate covered this class by accident, through its scale²/d factor, which is why main refused all six frames.

**The final state for a fillet whose centre is a near-tangent crossing**
- **The decision.** One classification of the offset pair's tangency, in two parts, both through the one `Tolerance` door:
- g against the band, as today: Zero means decided tangent, a single centre at the midpoint, with rims carrying g/2 each (≤ ε/2). In band (ε to Kε) it escalates.
- Then the conditioning margin `4·reach²·g − box²·ρ`, which is the lever √(ρ/g) against 2·reach/box, the same shape as `least_turn`'s and with no square root.
- Not Positive refuses, typed: the fillet's centre is too near the tangency of its offset curves to place it. The recourse is a radius further from the largest that fits, and the radius it names is the one that clears the margin.
- This applies alike to arc × arc and to line × arc, where g is |ρ| − |h|.
- The refusal joins the corner's envelope entries, because the pair's twin corner may build.
- **The centre**, on the Positive arm, is the `Circles` crossing (on line × arc, the product form). Its error is within the headroom in every frame.
- **The joints** are the centre's feet on the carriers, as already recommended. Their slide is R/|ρ| times the centre's cross-spoke error. With the centre now within the headroom rather than at ulps, that is at most (K−1)·ε·R/|ρ|. It still lies inside the stretch √(8rRε/|ρ|) except within about a factor of 1 of ρ's own band. The two leans needed for that, a near-tangent crossing and a collapsed leg, can coincide only there. (likely)
- **Fit and reach** read the centre, as recommended, now with an error within the headroom. So no verdict outside the sliver band differs between frames.
- **What each door answers:**
- `arc_fillet_trims`: refuses the in-band class typed, builds past it. It classifies fit only for a corner-side candidate; the unit is fixing the rival-candidate refusal.
- The path doors relay the refusal as a corner entry.
- The verify layer sees a centre within the headroom and joints on both carriers.
- A guided replay sees the same signs in every frame.

**What newly refuses against main** (the reach's definition at K = 10 and a 1e3 m box; for two nested legs g = 2·(r_max − r), r_max being the largest radius that fits):

| ε | refuses g below | two nested legs, ρ = 30: r within this of r_max |
|---|---|---|
| 1e-9 | ≈ 9.7e-9·ρ | ≈ 1.5e-7 m (about 150ε) |
| 1e-12 | ≈ 0.01·ρ | ≈ 0.15 m |

- **The r = ρ = 30 rows at ε = 1e-12:** main refused all six frames through the deleted gate. They stay refused, now uniformly and for the right reason.
- **At ε = 1e-9:** the band newly refuses the review's rows below g ≈ 3e-7, which main built and whose centre the review measured within 2.2ε. That is the box charge's price: about three decades of g more than the review's six frames needed. It is the same over-charge already put to you for the joint band and for `least_turn`, and its remedy belongs in the reach, in one place.
- **At r = ρ = 1, ε = 1e-12:** main and head both differed across frames. They become uniform refusals for g < 0.01 m.

**Alternatives**
- **(B) A tracker row and no gate.** Rejected. The stored loop sits 32,000ε off the exact one, and build against refuse differs by frame on bodies this unit newly admits.
- **(C) A centre promised only to its ε-family.** The circles tangent to both carriers within ε spread along the lens by about ε·√(ρ/g), and the rounding (u·s, under the admission rule) always lies inside that family. So the built circle is always a fillet within ε of tangency. Rejected all the same: the members of that family differ from one another as point sets by up to that spread, far above ε. Promising "some member" lets the loop move by more than ε between frames, which `[intrinsic.epsilon]` forbids. This is where the crossing parts from the joint.
- **(D) A band read at the scene's scale.** Kinder by about three decades of g, but the band is a verdict, and a scene-scaled one changes with the frame. It works only if profile computes in a frame local to the corner. That is the reach question again; I would not settle it at this site.

**Corrected statement of the class (replaces "every run it drops lies within ε of the fillet's own circle"):**

> Newly refused against main:
>
> (1) A fillet nested in a leg's circle (ρ < R) whose leg runs on past its tangent point by more than ε·R/ρ and less than K·ε·R/ρ. Its fit is in band and it escalates. Such a run can stand up to K²ε²R/(2rρ) off the fillet's circle, more than ε where ρ < K²εR/(2r). A run shorter than ε·R/ρ is dropped, the fillet ending on the authored anchor, and stands at most ε²R/(2rρ) ≤ ε off its circle.
>
> (2) A fillet whose offset curves cross so near tangency (g below ρ·(box/(2·reach))²) that the rounding of its inputs would move it past the headroom: for two nested legs, a radius within about 1.5e-7 m of the largest that fits at ε = 1e-9, or 0.15 m at 1e-12, when ρ = 30.
>
> (3) A leg whose ρ is within the band of zero: the fillet would be the leg's own circle.

**Confidence:**
- The crossing is a shape lever and the ratified rule covers it: likely.
- The band's numbers: sure, as arithmetic on the reach.
- The joint recommendation is unchanged: likely.

## For the orchestrator

- **Nothing run.** All measured numbers are the review's, on `oneround/fillet-centre` at 6492acfea6, which I did not re-run. My threshold arithmetic: centre error ≈ floor·√(ρ/g)/2 with floor = `ADMISSION_FLOOR` = 1.8e-12, required ≤ (K−1)·ε, which gives g ≥ ρ·(box/(2·reach))².
- **The box charge is about 30 times pessimistic.** The review's worst point (32,000ε at g = 3Kε, ε = 1e-12, frames to 900 m) implies an effective rounding of about 6e-14, roughly a thirtieth of the floor, so the box band refuses about 900 times more g than the measurement needed. If someone measures, the one number that sizes this is the worst centre error across the six frames at a g just above the band's edge: for example ρ = 30, ε = 1e-12, g = 0.01·ρ.
- **The review overstates "the loop's shape is right".** It is right only as tangency to both carriers. Against the exact fillet the arc moves by the centre's error. The tracker row `work/profile/two-offset-circles-crossing-near-tangency-place-a-fillet-centre-unread-by-any-gate.md` should be corrected to say this: a body exists, the deleted gate covered it, and the disposition is the extended tangency band.
- **MAJOR 3 is a separate defect.** The short straight leg's direction is re-derived from two points 8 µm apart instead of the authored direction. It is not the crossing; the fix is to read what the user wrote, and it is being done in the unit.
- **MAJOR 1 is a separate defect.** Fit is classified for a candidate whose reach is Negative. Only corner-side candidates should be fit-classified, and the recorded-sample invariance should be restated per class. It is being done in the unit.
- **Interaction to pin when implementing.** Within about a factor of 1 above ρ's band, a near-tangent crossing combined with a collapsed leg can push the joint's slide to the stretch's length. A row with both leans should confirm the fit stays frame-stable there.
- **The `[ev]` PR body needs:** the corrected class sentence above; the crossing band as a new refusal class with its numbers; and a line that the reach's box charge now prices three sites (`least_turn`, this band, and the joint band that was rejected), so Ev can weigh the reach once.
- No worktree, target directory or files. `/home/user/cad` is untouched.
