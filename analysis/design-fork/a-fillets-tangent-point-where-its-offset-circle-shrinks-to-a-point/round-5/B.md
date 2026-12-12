## For Ev

**Recommendation (likely).** Where a fillet's centre is the crossing of two offset curves that nearly touch, it should refuse wherever that crossing's lever passes the run's rounding reach. That lever is 1/sin α, where α is the angle at which the two offset curves cross. This is the ratified "Float rounding" rule ("where what is decided is singular at that pose and no re-posing removes it") applied to the tangent pose the offset clearances already decide. Here the rule fits, unlike the tangent-joint case, because this lever moves the shape itself. The recommendation on the joint does not change. The sentence Ev is told about the newly refusing class is corrected below.

Terms:
- **ρ** is a circular leg's offset radius, R ∓ r.
- **P** is the fillet centre.
- **g** is the offset curves' clearance, the margin the existing gates decide.
- **α** is the angle at which the offset curves cross at P. On arc × arc, sin α = d·h/(ρ₁ρ₂), where d is the centres' distance and h the half-chord. On line × arc, sin α = h/ρ.
- The **rounding reach** is `Tolerance::rounding_reach`, charged at the 1e3 m session box.

**Premise correction: the review's "the loop's shape is right" is false here (sure, measured).**
- The review argued that the built circle lies on both offset circles to rounding, so the shape is right. That argument shows only that the built fillet is a correct fillet of carriers moved by a rounding. It does not show the fillet is within ε of the fillet of the inputs as given.
- At a near-tangent crossing the centre's place along the lens is ill-conditioned in the inputs. The exact centre moves by about 1/sin α times any change of either offset curve, and the fillet circle moves with it as a rigid body.
- The fillet arc there sweeps about half a turn: the two joints sit on opposite sides of P. So the arc's midpoint, which faces the corner, moves along its own normal by the whole centre error.
- I checked this against 80-digit truth on the review's class (R = 60, r = ρ = 30, ε = 1e-12, 200 placements within 900 m of the origin). The midpoint's error, the centre's distance off both offset circles and sin α were:

| g | midpoint off exact | centre off both offset circles | sin α |
|---|---|---|---|
| 3e-11 | 3,500ε | 0.11ε | 1.4e-6 |
| 3e-9 | 340ε | 0.12ε | 1.4e-5 |
| 3e-6 | 9.6ε | 0.1ε | 4.5e-4 |
| 3e-3 | 0.33ε | 0.12ε | 1.4e-2 |

- So this lever, unlike the spoke slide (R/ρ) argued over the last four rounds, moves points of the loop by the full centre error. That is a shape error, not a vertex sliding along a curve.
- The joints themselves still only slide along their carriers here: at near tangency the carriers run parallel to the centre's drift. So the joint's promise is unaffected.
- **Why the box charge is the right one here.** The review's frame-to-frame disagreements come from each frame's inputs rounding differently: coordinates round at their own magnitude, up to the box. 1/sin α amplifies that. `[placement.frame]` asks that the body be the same in any frame, so the floor that matters is the box's, which is what the rounding reach charges.

**The final state for a centre at a crossing of two offset curves.**
1. **The centre** is the crossing placed by geom-core's `Circles` (on line × arc, by the product form). Unchanged from the unit.
2. **The pose** "offset curves tangent" is decided as today by the clearance gates (`fillet_offset_circles_external`/`_internal`, `fillet_offset_line_circle`), with one decision added beside them.
 - **The conditioning.** The crossing's lever 1/sin α may be at most reach/box. It is decided as `reach·d·h − box·ρ₁·ρ₂` on arc × arc and `reach·h − box·|ρ|` on line × arc, on its enclosure, through the one `Tolerance` door, in the shape of `least_turn`'s conditioning.
 - Not positive refuses: the offset curves cross too shallowly to place the fillet's centre. The lever is a radius further from the largest that fits, or legs that meet more steeply.
 - The decided-tangent arm (clearance Zero) and the sliver band keep today's meaning: one centre, or escalation.
3. **The joints** are P's feet on the carriers, as in the unit. They lie on their carriers to ulps. They slide along them only by P's own error, which this decision holds within the headroom.
4. **Fit and reach** read the centre as in the unit. With the conditioning positive, the centre (and so every fit margin) is within the headroom (K−1)·ε of exact in any frame, and no verdict outside the sliver band can differ between frames.
5. **Each door's answer:**
 - The arc door and the builder door give one refusal, at the crossing, for both legs. It joins the refusal envelope as an entry for that corner, because the pair's other corner may build.
 - `Profile::validate` and the verify layer are unchanged.
 - The `Interval` lane escalates where the conditioning's enclosure straddles zero.
6. **What newly refuses against main.** Crossings with sin α below box/reach, on arc × arc and line × arc alike:

| ε | sin α below | α below about | lens of equal ρ: refuses g below |
|---|---|---|---|
| 1e-6 | 2e-7 | — | — |
| 1e-9 | 1.97e-4 | 0.011° | 1.9e-8·ρ |
| 1e-12 | 0.2 | 11.5° | 0.02·ρ (0.6 m at ρ = 30) |

 - Main refused the review's r = ρ = 30 rows through the deleted lever gate, which caught them by accident of its R/ρ law. It built the r = ρ = 1 rows in some frames and not in others. This decision refuses both, in every frame.
 - The price at ε = 1e-12 is high. It is the same price `least_turn` pays, and it is what frame-invariance costs with a 1 km box at that ε. Measured on a single frame at a ~60 m scale, the midpoint passes ε only below sin α ≈ 1e-3. Easing the price would mean asking whether the reach should be charged at something smaller than the box, a question about the reach that would affect `least_turn` as well.

**The joint: my recommendation is unchanged.** The joint's place is promised to the stretch where fillet and leg agree within ε (the state Ev's `[ev]` PR describes). The line between the two cases is the ratified rule's own:
- The spoke lever (R/ρ) moves no point of the loop beyond rounding, and every decision that read it is re-posed onto the centre. So no band.
- The crossing lever (1/sin α) moves the fillet itself, and no re-posing removes it. So it takes the band at the rounding reach.
- The PR should say both, so that Ev sees why one lever is banded and the other is not.

**The corrected sentence for the class Ev is told.** Replace "every run it drops lies within ε of the fillet's own circle" with:

> "On a nested leg (|ρ| < R) the fit is read at the centre, so a leg continuing past its joint by less than K·ε·R/|ρ| has no decided run. Below ε·R/|ρ| the fillet lands on the authored anchor, which lies ε²·R/(2r|ρ|) off its circle: within ε wherever |ρ| > ε·R/(2r). Between the two, the fit escalates rather than drop the run. Such a run can stand up to K²ε²R/(2r|ρ|) off the circle, 3.8ε at |ρ| = 1.2·Kε, below ε only for |ρ| above about K²ε·R/(2r). Separately, a corner whose offset curves cross at sin α below box/reach (above) refuses."

**Not part of the class.** A refusal for a rival centre's fit (review MAJOR 1) is a defect being fixed in the unit. A candidate that reach rules out is never emitted, so its fit is a decision nobody consumes, and it must not abort the resolve.

**Confidence.**
- The crossing lever moves the shape: sure (analytic and measured).
- The band at the reach is the ratified answer: likely.
- The refusal numbers: sure, read off the reach at K = 10.
- The joint recommendation unchanged: likely.

## For the orchestrator

- **What I ran.** A Python check against 80-digit truth: the `Circles` placement transcribed, a lens of R = 60, r = 30, centres within 900 m of the origin, ε = 1e-12, 200 placements for each g. The table above is its output. I did not build the crate, and I did not read `origin/oneround/fillet-centre`. The scratch directory under `~/.local/share/cad-work/` is removed; `/home/user/cad` is untouched.
- **Correct the review and the tracker row.**
- The review's "the loop's shape is right" for MAJOR 2 is backward-error reasoning. The forward error at the arc's midpoint equals the centre's.
- `work/profile/two-offset-circles-crossing-near-tangency-place-a-fillet-centre-unread-by-any-gate.md` should be closed by this decision, not left as a row. Its text is wrong on both points the review names, and the lever is shape-bearing.
- The older `work/profile/a-line-arc-near-tangent-crossing-resolves-coarser-than-eps.md` is the same lever in `seg::line_arc`. It is not a fillet, but it is the same pose; the reach decision may belong there too, separately.
- **An open consequence I did not resolve.** The decided-tangent arm (clearance within ε) places the one centre at the foot. Two exact crossings may stand about √(g·ρ) from it, e.g. 2.7e-6 m at ρ = 30, g = 0.5ε, ε = 1e-12. The codebase justifies that arm by its rims being within the band. That is the band's declared tangency, a backward-error reading, and I have left it as main has it. If Ev rules that "within ε of the fillet asked for" is meant forward everywhere, that arm needs the same conditioning, and the endorsed largest-tangent radius (r = (R₁ + R₂ − d)/2) would then refuse in band. Worth a sentence in the `[ev]` PR or a row.
- **Spelling of the conditioning.** I would spell it in the clearances' own `Circles` value (`d`, `half_chord`) so the margin and the crossing read one set of factors. It belongs after the clearances, in the order the deleted gate stood.
- **Review MAJOR 3** (a short straight leg's direction re-derived from two points 8 µm apart) is the same family: a lever the authored direction would remove. Agree with fixing it in the unit, using the authored direction.
- **For the PR body.** The `[ev]` PR's frame claim ("0 verdicts differ between frames") needs restating once both fixes land. The claim is supported only outside the decided-tangent arm.
