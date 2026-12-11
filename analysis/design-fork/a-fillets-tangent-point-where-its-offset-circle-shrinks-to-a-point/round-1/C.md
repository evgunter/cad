## For Ev

**Recommendation (likely): delete the lever gate and its fitted count, and put no rounding gate in its place.** Two parts are not a fork: re-pose the centre, and refuse a radius within the band of the leg's own. One part is yours to rule on: a fillet is held to its circle, not to where its tangent point sits along a leg (B below). If you hold the tangent point's place to ε, the answer is A.

Terms.
- **ρ** is a circular leg's signed offset radius `R − σ·τ·r`: the distance from that leg's centre to the fillet's centre.
- The **spoke** is the fillet centre minus the leg's centre; the tangent point is the leg's centre pushed `R` along it.
- The **slide** is how far an emitted tangent point sits from the exact one, along its leg.
- The **band**: a margin within ε reads Zero, within Kε escalates.
- The **rounding reach** is the `Tolerance` door "Float rounding" already has: the longest lever over which a short chain's rounding fits `(K − 1)·ε`.

### Premise check: the amplification is two things, and the gate measures the formula's

I transcribed `ArcCarrier::offset_circles` and `Leg::tangent_point` into Python and ran them against an 80-digit reference: 1,500 corners per row, small ρ on one leg, ordinary crossing angle. The Rust itself was not run. Worst values, unit scene:

| Placement, small ρ on | ρ range | centre error | slide |
|---|---|---|---|
| today's, outgoing leg | 1e-4 to 1e-3 | 5.4e-12 | 6.3e-8 |
| today's, outgoing leg | 1e-6 to 1e-5 | 4.7e-10 | 3.9e-4 |
| today's, incoming leg | 1e-8 to 1e-1 | ≤ 1.5e-15 | about 2·u·scale·R/ρ |
| `geom_core::Circles`, either leg | 1e-8 to 1e-1 | ≤ 2.2e-15 | about 2 to 3·u·scale·R/ρ |

- **The formula's part (sure on the arithmetic, likely for the Rust).** `offset_circles` takes the half-chord as `√(ρ₁² − along²)`, a difference of squares on the incoming leg's circle. When the outgoing circle is the small one, that throws the centre off it by about `u·scale²/ρ₂`. This is what the gate's law `C·R₂·scale²/(d·|ρ₂|)` tracks.
- **The re-posing is already in the tree.** `geom_core::Circles` forms the half-chord from the two clearances the gates have just decided. `offset_circles` already builds a `Circles` for those clearances, then places the centre by the textbook form. With `Circles` the centre, the stored arc and every point of it are right to about 3 ulps at every ρ tried, on either leg, 700 m from the origin and at 1/100 scale.
- **The asymmetry is the formula's too.** "Only the outgoing leg is exposed" is which circle the formula stands on, not geometry.
- **The gate does not deliver what it says.** Its text says it keeps the tangent point within ε along its carrier. At ε = 1e-9 it accepts most of the first row above, where the slide is 63ε. With today's formula the slide grows as `1/ρ²`.
- **The geometry's part (sure).** `R/|ρ|` is the true sensitivity of the tangent point's place along its leg, on both legs and on line × arc, and no formula removes it. The census was right that far.
- **But the shape barely feels it.** There the fillet circle and the leg's circle part only quadratically, so a slide `s` moves the loop by `s²·|ρ|/(2rR)`. With a well-placed centre that is below an ulp wherever ρ is decided nonzero. Measured: the loop stays within 2e-15 while the slide reaches 1e-7.
- **The line × arc numbers are probably a different lever (unsure).** The 2 of 762,686 corners look like offset carriers crossing near tangency, not a shrinking circle. That lever does move the shape. It is a separate question; the orchestrator has the measurement.

### The fork: what a fillet's tangent point is held to

**B (recommended, likely). The fillet is its circle.** `[intrinsic.epsilon]` says every point lies within ε of where it should. I read that of the loop's points, not of a joint's place along two circles that agree far inside ε around it.
- Makes true:
- The centre is placed by `Circles`.
- The tangent point lies on its leg's carrier, on the spoke of the stored centre.
- `LEVER_ULPS`, the least lever, the tripwire literal and `FilletOffsetLeverTooShort` are gone.
- Nothing holds a count of roundings.
- **ρ within the band of zero refuses at `fillet_enclosing_carrier`**, on every circular leg, in that gate's existing words ("too close to the leg's own carrier radius to tell whether the fillet would swallow that carrier"). Today that gate's Zero is passed on. It then tells the lever story on the outgoing leg and is not refused at all on the incoming leg or on line × arc.
- **Fit is read at the centre.** Fit asks which side of "the fillet that ends exactly at the leg's end" this fillet is on. So its margin is the distance between those two centres, `Δθ·min(R, |ρ|)`, where today it is the run `R·Δθ`. That margin rounds at the scene's ulp, and it is a real distance at which the claim holds or fails. On a Zero fit the arc lands on the authored anchor, as the incoming side already does.
- Leaves possible: the same fillet built in two frames can land its joint about `3u·scale·R/|ρ|` apart along the leg, while the two loops agree to ulps. Near a leg with small ρ, fit escalates over a longer stretch before the leg's end (`Kε·R/|ρ|`).
- Reversible: yes. A's decision can be added later.

**A. The tangent point's place is held to ε.** Same centre re-posing and same deletions, but the gate stays as a conditioning decision of the shape `least_turn` already has: the lever `R·box/|ρ|` is at most the rounding reach, on every circular leg, line × arc included.
- Makes true: every emitted vertex is within the headroom of its exact place, and one construction lands on one vertex in every frame. The refusal names a true lever, `|ρ| ≥ R·box/reach`.
- Costs in the final state: it refuses fillets whose shape is right to ulps. The band is `|R − r| < 2.0e-4·R` at ε = 1e-9 and `< 0.2·R` at ε = 1e-12, the same for a 1 cm part as for a 1 km one, because the admission rule reads the box and not the scene. Against today's gate that is 3.5 times wider at unit scale and newly applies to the incoming leg and to line × arc.
- Defensible if a joint's place is itself something the kernel promises.

**Rejected: bounding the tangent point at `Interval` inside the `f64` run** and deciding the enclosure's width. That is a rounding bound read and decided at `f64`, which the sentence approved on PR 8299 rules out.

**Worked example.** Leg radius 1 m, fillet 0.999999 m (ρ = 1 µm), ε = 1e-9.
- Today: refused on an outgoing leg, built unchecked on an incoming one.
- A: refused on both.
- B: built on both. The arc is within 2e-15 m of the exact one. Its joint is about 1e-9 m from the exact joint in a unit scene (about 1e-7 m at 700 m from the origin), where the two circles are 5e-21 m apart. A leg whose end is within 1 cm of the joint escalates at fit.

### Ratified text I would change

- `crates/profile/README.md`, "Enclosing tangency". "Zero … is not the enclosing class, and this gate lets it through: it is a collapsed lever" becomes: Zero refuses here. The sentence is agent text from implementation PR 4259, which has no comment of yours; the ratified ruling there (#1210, the Negative class) is untouched. (likely)
- The same page loses its `fillet_offset_lever` sentences and gains one clause saying what a fillet's tangent point is held to. That clause is the fork above.
- DESIGN `[intrinsic.epsilon]`: I propose one clarifying sentence either way, saying whether a tangent joint's place along its curves is a point "where it should" be. I have not written a guess into it.

## For the orchestrator

**The brief's premise.** The census reading is half right, as above. The site is not "geometry, so nothing replaces the count": the fitted law fits the formula's error.

**Existing rows.**
- `work/profile/offset-circles-centres-are-placed-by-differences-of-squares.md` (open, P2) is this defect, recorded "not reproduced at this site". The transcription reproduces it. Either answer closes it.
- `work/profile/offset-circles-representation-floor-claim-is-false-at-the-box-edge.md` is moot once the gate's doc goes.

**Not checked.**
- The Rust was not built or run. Only the same-side crossing arm (σ·τ = +1 on both legs) was transcribed.
- The nine sweeps behind `LEVER_ULPS` are not in the tree. That its "defect" is the stored-arc residual is inferred from `check_corner`'s oracles (a), (c), (d) and the fit to my numbers.
- The attribution of the two line × arc corners.
- Whether `[intrinsic.epsilon]`'s sentence is Ev's wording. It entered in the 2026-10-16 restructure and I traced no further.
- B's fit margin is not prototyped.

**Errors in `sugar.rs` docs, which go with the gate under either answer.**
- `offset_circles`' derivation takes the across-spoke component as `δalong·half/|ρ₂|`. That ignores that `half` moves with `along`; the true term is `δalong·ρ₁·cos φ/half`, hence two powers of `1/ρ₂` in the slide.
- `Leg::tangent_point`'s "which is what a conditioning gate should be measured against" and `OffsetLeverTooShort`'s "cannot be placed ALONG that carrier within ε" describe a bound the gate does not hold.

**What B touches beyond the gate.**
- `path.rs` `end_side_at` absorbs the anchor into `t2` on a Zero fit. With fit read at the centre, `t2` can be `ε·R/|ρ|` from the anchor, so the arc must land on the anchor instead.
- `fillet_leg_reach` is an exact-order sign and does not change.
- The `Interval` lane's box of a tangent point widens by `R/|ρ|` along the leg, so stored-form reads spelled through that box may escalate where `f64` builds. A rim spelled from the centre (`R − |P − O|`) would not. (unsure)
- Today's Zero versus in-band split on ρ tells two stories for one decision, against `[tolerance.recourse]` (i). B removes it.
- Also touched: the gate table, the "nine fillet gates" count in the README, the `pncad-py` tag, and the `editor-core` and `fillet_recourse_followability` rows.

**Off the question, to file under profile.** The centre's own lever is the crossing angle of the offset carriers.
- With `Circles` placement, measured centre error is about `u·ρ·ρ/half-chord`, independent of distance from the origin.
- At a clearance of 1e-11 (the band edge at ε = 1e-12) it is 1e-10 m with unit radii. At 1e-8 (the band edge at ε = 1e-9) it is 4e-12 m.
- It is first-order in the shape for a fillet near a half turn, and it is on arc × arc and line × arc alike.
- "Float rounding" already names the remedy: the tangent pose's band reaches as far as the lever passes the rounding reach. `review_s2`'s `IntervalLane::MayEscalate` rows are the same fact seen from `Interval`.
- I did not file it; I am read-only here.

**Scripts.** Left in place, safe to delete:
- `/root/.local/share/cad-work/designer-7400390b-fillet-lever-k3v9/exp.py`
- `/root/.local/share/cad-work/designer-7400390b-fillet-lever-k3v9/exp2.py`
- `/root/.local/share/cad-work/designer-7400390b-fillet-lever-k3v9/exp3.py`

Run with `python3 -I exp2.py <that directory> 1500`. No worktree or target directory was made, and nothing in `/home/user/cad` was touched.
