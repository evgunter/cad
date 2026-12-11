## For Ev

**Recommendation: remove the `fillet_offset_lever` gate, `LEVER_ULPS` and `least_lever`, and make two changes in their place.** (likely)

1. **Compute the fillet centre in the cancellation-free form the tree already has.** Today `ArcCarrier::offset_circles` places the centre P with the textbook `along = (d²+ρ₁²−ρ₂²)/2d` and `half = √(ρ₁²−along²)`. It should use geom-core's `Circles::radical` / `Circles::half_chord`, which build the same two values as products of the clearance margins the gates above have already decided. `Leg::offset_line_circle`'s half-chord `√(ρ²−h²)` changes the same way, to `(|ρ|−|h|)(|ρ|+|h|)`, whose first factor is the margin `fillet_offset_line_circle` decides.
2. **Make the offset radius ρ = R − σ·τ·r the only decision about the collapse.** It is classified once on every circular leg, as `fillet_enclosing_carrier` already does:
 - Negative: the fillet would enclose the carrier, refused as today.
 - **Zero: refused.** The requested radius is the carrier's own radius to within ε, so the fillet would be the leg itself, and the spoke the tangent point divides by can vanish.
 - Positive: built, with every value treated as exact.

 The Zero rule is the same on both legs and on arc×arc and line×arc corners. Its lever is |ρ|, which is a true lever: a smaller ε decides it in the request's favour.

**Premise check: the brief is half right.** (sure on the math; checked numerically)
- The tangent point's position along its carrier really is ill-conditioned by `R₂/|ρ₂|`, and that sensitivity is the geometry's own: where two nearly equal circles touch internally, the contact point is poorly defined. No re-posing removes it.
- Check: with the exact formula at 60 digits, moving one carrier centre by 1e-16 along the line between the centres moves the tangent point by 7.0e-8 when ρ₂ = 1e-9.
- But that position is not what the contract measures, and the shape is well conditioned.
- In the same check the moved tangent point stays within 7e-17 of the true fillet circle.
- The reason: two internally tangent circles separate only by about `ρθ²/2` at an angle θ from their contact point. A slide of `(R/ρ)·δ` therefore costs about `R·δ²/(r·ρ)` of shape, capped at 2ρ, so never more than about δ. Here δ is the centre's own error.
- Joint tangency moves by about δ/r, with no amplification.
- **The part of the error that grows as 1/ρ₂ comes from the formula.** In a 300-corner f64 sweep per ρ₂, comparing the textbook form with the clearance-product form:

| ρ₂ | centre error, textbook | centre error, product form | stored radius/tangency error, product form |
|---|---|---|---|
| 1e-3 | 9.4e-13 | 7.6e-16 | 5e-16 |
| 1e-7 | 7.7e-9 | 7.5e-16 | 5e-16 |
| 1e-9 | 2.9e-8 | 1.1e-15 | 5e-16 |

With the product form, only the tangent point's slide remains (3.1e-9 at ρ₂ = 1e-7), and it costs no shape.
- **So the gate guards a quantity the contract does not ask for**, at a high price in capability. On the pinned witness at ε = 1e-12 it refuses a fillet whose radius is 7.3 cm away from a 0.567 m carrier's (|ρ| = 2.9e-4 against a least lever of 7.3e-2).
- The `Leg::tangent_point` and `offset_circles` docs say the slide "shows up in the emitted fillet's radius and tangency". That is false: those errors track the centre's own error, which the product form brings to the ulp floor.

**What "the tangent point" means under the recommendation.** Where a fillet hugs its carrier, every point of the stretch where the two lie within ε of each other is a tangent point to within ε. The construction picks one, the carrier point nearest the centre, and stores it. `fillet_leg_reach` and `fillet_leg_fit` then decide about that stored joint, which is what the verify layer reads too, not about the exact real contact point, which ε cannot observe.
- Consequence: when the exact contact point lies within about `(R/ρ)·ulp` of the corner or of the leg's far end, an ulp of input can flip the result between building and refusing. Either way, anything built is within ε of a radius-r fillet tangent to both legs. (likely)

**Alternatives weighed**
- **(B) Evaluate the reach/fit setbacks at `Interval`; escalate when the enclosure straddles.**
- For: keeps every refusal about the exact contact point, holds no count, and is the PR 8299 sentence applied literally.
- Against: it escalates corners whose emitted shape is fine, purely because a non-observable position is uncertain. It needs a local lift to `Interval` inside an f64 run; that has precedent in `circle_torus`.
- Choose B over A if you want refusals to be about the exact tangency rather than the stored joint. Both are reversible. I lean A.
- **(C) Keep a gate, derived from the ratified "least turn's pole" device (the pose band reaches as far as the lever passes the rounding reach).** Rejected.
- No fitted count, but it charges for a slide that costs no shape.
- At ε = 1e-12, K = 10 and the 1e3 box, the rounding reach is about 5e3, so the gate would refuse |ρ₂| < R₂/5. That is worse than today.
- **(D) Status quo.** Rejected. It holds a fitted count, it is asymmetric between the legs, it leaves line×arc ungated (a gap that turns out not to be one), and its refusals say "short lever" where the shape is fine.

**Final state under the recommendation**
- Removed:
- `LEVER_ULPS`, `least_lever`, the `fillet_offset_lever` gate (eight fillet gates instead of nine) and its tripwire literal near ε ≈ 2.53e-10.
- The derivation of the incoming/outgoing asymmetry.
- The "line×arc is an open gap" paragraph.
- The refusal changes:
- `OffsetLeverTooShort` becomes a Zero-ρ refusal on one leg, carrying `{leg, carrier_radius, offset_radius}`, with no least lever.
- Because ρ depends on the corner's turn side, it is a fact about the corner. It joins the refusal envelope as an entry, as `EnclosesLegCarrier` does, instead of aborting the whole resolve. The twin crossing turns the other way and may legitimately build.
- Can now be built: corners with |R − r| above about Kε, on both kinds of corner.

**Ratified text that changes** (`crates/profile/README.md`; this is a design choice, so it waits for you):
- "Zero (r within the band of R) … is a collapsed lever. `fillet_offset_lever` refuses that on the outgoing leg …"
- "`fillet_offset_lever`, whose least lever grows as ε shrinks …"
- The envelope's "`FilletOffsetLeverTooShort` aborts the resolve … a conditioning fact about the run" and its "outranks the envelope" sentence.
- "nine fillet gates".

`git log -S` finds the first two clauses only at commit 4a13065267 and the third at a fix pass. I found no wording of yours behind them; they describe the gate and go with it.

**Confidence**
- Geometry vs formula split: sure.
- That the shape is insensitive to the slide: sure.
- The stored-joint semantics for reach/fit: likely.
- That Zero should refuse rather than build: likely.

## For the orchestrator

- **Numerical checks.** I wrote a mpmath oracle with synthetic arc×arc corners (R₁ = 1, R₂ = 0.5, ρ₂ from 1e-3 to 1e-9, offset circles crossing, including near-tangent ones). It did not run the kernel. The kernel's bulge read-back is approximated by the circle through t1 and t2 at P's split. It ran in a scratch directory, now removed.
- **Line×arc not simulated.** Its claims rest on the same algebra (likely).
- **The `LEVER_ULPS` sweeps' "defect" metric is not in the tree.** The 300k-corner sweeps and the 762,686 line×arc sweep were one-shot. Whether the 1.8e-9 and 3.9e-10 figures measured the slide or the textbook formula's centre error, I could not tell. Either way the gate does not track a shape defect.
- **Possible defect, unchecked.** On the incoming leg, ρ₁ in the Zero band (including exactly 0.0 when r == R₁) reaches `tangent_point`, which divides by `|P − O₁|` ≈ |ρ₁|. That spoke may be about 0. I believe it is reachable only behind a turn in band, but I did not verify it. The recommendation's Zero refusal closes it regardless. Worth a probe or an issue if the recommendation is not taken.
- **Off-question, already in the answer.** `offset_circles` constructs `Circles::new(dist, r1, r2)` for the clearances and then ignores its `radical()` / `half_chord()`. This is an independent improvement even under option D.
- **Tests and callers that move with the change:**
- `review_s2.rs` (the tripwire row and the "collapsed lever refuses typed on every band" row).
- `fillet_refusal_envelope.rs`, `fillet_recourse_followability.rs` (`lever_lens_least_lever`), `gate_kinds_followed.rs`.
- `review_fillet_recourse_arm_r{1,2}_probes.rs`.
- editor-core `refusal_concision_chains.rs`, the pncad-py tag `fillet_offset_lever_too_short`, `fillet_recourse.rs`, `tests/recourse_roster.rs`.
- **Brief wording.** The brief's "within ε of the fillet the user asked for" is the right criterion. It is the census's "tangent point within ε" that was the wrong one.
