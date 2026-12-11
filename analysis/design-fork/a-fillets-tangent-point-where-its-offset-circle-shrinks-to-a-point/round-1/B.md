## For Ev

**Recommendation (likely).** Most of the error that `LEVER_ULPS` stands in for comes from the formula, not the geometry. Three steps:

1. **Re-pose the fillet centre (sure, not a fork).** `ArcCarrier::offset_circles` should place the centre P with geom-core's `Circles` half-chord, the factored form, and stop using its own textbook placement.
2. **Delete the fitted law.** That means `LEVER_ULPS`, `least_lever`, the tripwire literal, and the "a large move can refuse again, or bring the carriers closer" recourse.
3. **The one real fork: the collapsed offset radius.** Decide it once per circular leg: both legs, on arc×arc and line×arc corners alike. It becomes the Zero arm of the ρ classification that `fillet_enclosing_carrier` already makes. Below I lean **A**, with **B** as the defensible alternative.

Terms used throughout:
- ρ = R − σ·τ·r is a leg's offset radius.
- P is the fillet centre.
- t is the tangent point: P pushed out along the spoke P − O, from the carrier's centre O out to the carrier.
- The **gain** is R/|ρ|: how far t moves along its carrier per unit of error in P across the spoke.

**Premise check.** I measured both formulas against 80-digit truth over 400 random arc×arc corners for each value of ρ₂ (1e-2 down to 1e-12), skipping corners where the offset circles are near tangent:

| ρ₂ | P error, current formula | P error, factored form |
|---|---|---|
| 1e-4 | 1.2e-10 | 5e-15 |
| 1e-6 | 2.1e-8 | 5e-15 |
| 1e-8 and below | ~6e-8 | ~5e-15 |

- **The formula's part (sure).** The code computes `half = √(ρ₁² − along²)`. That is the placement geom-core's own `arc/pair.rs` doc names as taking "the crossings off the smaller circle by up to its whole radius". With the factored form, the drawn fillet's shape error (its centre error, the radius error at each end, and the junction gap below) stays about 5e-15 at every ρ₂.
- **The asymmetry is the same thing.** Only the outgoing leg was gated, and its doc credits an "identity" on the incoming leg. The textbook form cancels only on the second circle, so the asymmetry is the formula's, not the geometry's. It also explains why `d` and `scale²` appear in the law, and why the current recourse says a bigger move "can refuse again".
- **The geometry's part (sure).** With P exact to a few ulps, t still slides along its carrier by about 15·u·R/|ρ| on both legs. That is real sensitivity and no formula removes it. But it does not move the shape: near t the fillet circle and the carrier separate by only s²|ρ|/(2rR) at distance s. So a slide of (gain × P's error) changes the drawn curve by R·δ²/(2r|ρ|), where δ is P's error. That is under 1e-15 for any nonzero ρ an `f64` can hold. **What `profile` emits is within ε without any gate once P is re-posed.**
- **What the slide still breaks:**
- The decisions that read t's position along an arc leg: `fillet_leg_fit` and `fillet_leg_reach`, which read the setback as an arc length.
- ρ = 0 exactly, where the spoke has zero length and t divides by zero.

**Option A: a pose band at the rounding reach (lean, likely).** This uses the mechanism of the least turn (fork 270, the `[ev]` PR that put the rounding reach into "Float rounding").
- **What it decides.** The ρ classification has three arms:
- Negative: the leg's carrier is enclosed, refused as today.
- Zero: collapsed. Its band reaches as far as the gain passes the run's rounding reach. P's rounding is the admission floor (a short chain on coordinates inside the box), so t is determined at ε only if R·box/|ρ| ≤ reach. It is decided as `reach·|ρ| − R·box` on its enclosure, through the one `Tolerance` door.
- Positive: build.
- **The least |ρ|** is R·`ADMISSION_FLOOR`/((K−1)ε) ≈ R·2e-13/ε at K = 10:

| ε | least \|ρ\| under A | today |
|---|---|---|
| 1e-6 | ≈ 2e-7·R | — |
| 1e-9 | ≈ 2e-4·R | about 1.3e-4·R |
| 1e-12 | ≈ 0.2·R | 0.06–0.13·R |

- **Worked example: the mined witness** (R = 0.567, |ρ| = 2.89e-4). It still builds at 1e-9 and refuses at 1e-12. Its crossover moves from 2.53e-10 to about 3.9e-10.
- **Pros:**
- No count at the site: the only rounding number is the run's one statement.
- Symmetric across both legs, and it closes the line×arc gap.
- The refusal's lever is real and has a value: move r at least R·box/reach away from R. It never re-refuses on a larger move, and it no longer mentions bringing the carriers closer.
- It leaves the consumers unchanged and is easy to reverse.
- **Cons:**
- It refuses near-collapse corners even when no fit or reach decision is near zero.
- It is harsh at ε = 1e-12 (r within about 20% of R refuses). That is the box convention of the admission rule, which the least turn shares.

**Option B: re-pose the consumers (unsure).**
- **What it decides.** Zero means only that |ρ| is within the band: the fillet circle is the leg's carrier at this tolerance. No conditioning gate.
- **What it re-poses.** The fit and reach decisions on an arc leg read P's signed distance from the spoke line through the anchor (or the corner), ρ·sin β, where β is the angle at O from that anchor or corner to t. Its error is about the size of P's.
- **Pros:**
- Most capability: nothing past the band refuses.
- Every margin is in ε currency.
- It is the semantically exact statement: the shape does not care where t sits.
- **Cons:**
- The Zero window becomes s ≤ band·R/|ρ|, and a Zero fit snaps the arc's end to the anchor. That is shape-sound only for |ρ| ≳ K²εR/(2r), so the window needs its own derivation.
- β near π needs care, because sin β also vanishes there.
- The setbacks reported in refusals stay ill-conditioned (they are diagnostics, not decisions).
- Reversible, but it changes two more gates.

**Ratified text this changes.** In `crates/profile/README.md`:
- The paragraph "Zero (r within the band of R) is not the enclosing class … `fillet_offset_lever` refuses that on the outgoing leg". It was written by an agent in a profile commit, with no ruling found.
- The sentence "`fillet_offset_lever`, whose least lever grows as ε shrinks". Under A it still grows; under B the gate goes away.
- The "Float rounding" rule itself is unchanged: A is that rule applied.

**Confidence.**
- Re-posing P removes the shape error: sure, measured.
- The slide is the geometry's and leaves the shape within ε: sure.
- A's region is close to today's: likely.
- B's Zero window: unsure.

## For the orchestrator

- **Brief errors.**
- The census read the 1/|ρ₂| divergence as the construction's property. That is half right: the tangent point's place along the carrier is intrinsic, but the defect the gate bounds (P off the second circle) is the textbook formula's. The doc's derivation also drops the dominant term of P's error, the half-chord's response ρ₁/half, which is why the law looks like one power of ρ.
- The incoming leg is not held by an identity. It is held because the textbook form happens to cancel only on the second circle.
- **Latent defect (likely, unverified end to end).** Today an incoming-leg ρ₁ that is Zero reaches `offset_circles` as a near-point circle. The clearances then call the pair tangent, P becomes the midpoint of the two near points, and t₁'s spoke is about band/2 long in an arbitrary direction. So t₁ and its fit and reach readings are arbitrary there. A and B both close it by giving the Zero arm to both legs.
- **Not checked.**
- What "defect" the 300k-corner sweeps and the 2-in-762,686 line×arc count actually measured: the harness isn't in the tree. My guess is the tangent point against the exact tangent point (the intrinsic slide), which is not a shape defect.
- `Leg::offset_line_circle` uses √(ρ² − h²) with h ≤ ρ. It does not cancel, so I expect it is already well posed. I did not measure it.
- Whether P via the `Circles` placement counts as a "short chain" for the admission floor: it has /2d and a √, with d definite. I believe so.
- **Implementation notes.**
- `offset_circles` already builds `Circles::new(dist, r1, r2)` for its clearances, so it should take `radical()` and `half_chord()` from that same value. Its margins and crossings then read the same factors bit for bit, as `seg.rs`'s `carrier_pair` does.
- Option A's decision belongs beside `fillet_enclosing_carrier` as one three-arm reading of ρ, not after the clearances. The rows `an_uncertifiable_tangent_point_refuses_instead_of_being_returned` and `a_collapsed_offset_lever_refuses_typed_at_every_band` re-pin to the new crossover. `work/ciw/D380.md`'s rename of that row can land with it.
- Under A the gate's recourse sentence and `validate.rs`'s gate table row change too.
- **Off-question.** Near-tangent offset circles (half ≪ ρ) leave P ill-conditioned in the gap. That is the clearances' existing business, and it is related in kind to `work/profile/a-line-arc-near-tangent-crossing-resolves-coarser-than-eps.md`. I did not file anything.
- Read-only throughout. My scratch directory under `~/.local/share/cad-work/` has been removed.
