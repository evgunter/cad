# Designer B: what a decided divisor proves

## Recommendation (likely)

**Neither reading as posed. It is three questions, and the arm's consumer picks which one.** A pose decision fuses up to three things, and each arm of it is acted on as exactly one of them:

1. **A licence to divide.** The arm only lets a formula divide (a foot, Cramer, Newton's step, a normalisation). That is the band's verdict on one number: the divisor held against the length the quotient is consumed over (`ε/sine` against the arm). It says nothing about where any point of the body stands, so the claims are not its business. Its only arm acted on is the definite one. Zero and in band are the same outcome, "not licensed". A failed licence refuses in band (or skips the candidate), never as a pose claim ("parallel", "share a line"). The arm is read once, from below, since a shorter arm is stricter.
2. **A claim over an extent.** The arm is acted on as where an extent's points stand against another carrier ("the face lies in the plane", "the planes meet in no line inside the reach"). It is one of the claims, owed what proves it, and "Where none of the claims a verdict acts on is proved, the reading is in band" binds it. It is decided from the stand-off (the All door's cover range, or the Some door at a known point), **not** from divisor × lever. Then, where the formula divides, the divisor is decided only as a licence on that arm.
3. **A fact at one point.** The arm is acted on as a fact about one point (the corner is an axis pole, the line is tangent at the corner). That is the band's Zero or definite sign at that point. The ratified text already says so: "At one point the claims are the band's Zero and definite sign."

So re-posing is right that the pose comes first. The claims say what deciding a pose *over an extent* proves. The test per site is not "is it a sine" but "what does each arm's consumer read". Why: a divisor is a datum of two carriers, with no point in it. A tilt times a lever is a width (ratified, PR 7948), so it proves an extent claim only as the half-width about a datum read at a site. A licence needs no such claim, because what it bounds is the quotient's rounding, not the body.

## Premise check

- The brief asks whether "a pose's definite arm" is one thing. It is not. At three of the five sites the definite arm is only a licence. At one (`meeting_lines_hold`) the **Zero** arm is the claim. At one (`line_pairs`) both arms are claims and the licence is incidental. The question "band verdict or claim" is per arm.
- **Textual hazard (sure).** Read literally, "Where none of the claims a verdict acts on is proved, the reading is in band" is vacuously true of a verdict that acts on no claim (a licence), which would put every licence in band. That reading is plainly not meant, but nothing rules it out. That is why the scoping report could not turn the passages into an instruction.

## The sites under the recommendation

| site | decided quantity is about | arms acted on as | change |
|---|---|---|---|
| `cap_pair_corner` sine | a pair of carriers (two caps), no point | Positive: licence for `CapPair::foot`. Else: typed refusal "parallel or nearly so" | Read the arm from below only. Zero and in band refuse as one in-band refusal, worded as unresolvable against the corner's edges, not "parallel". Today's comment ("the typed refusal on Zero claims the caps parallel, which only the arm from above proves") goes. **No outcome changes**: Positive from below already implies Positive from above. |
| `cap_pair_corner` `rho_line`, `det`, `tangent_foot` | one point (the corner) | pole arm, root vs foot | Band verdicts at one point. Unchanged. |
| `meeting_lines_hold` (`meeting_pairs`' sine levered at `frame.region.reach_from(axis.origin)`) | every point of the scope's region (B's stand-off against A) | Zero → `continue`, documented as "Parallel over the scope's reach, the pair meets in no line inside it" | **A claim site that under-proves today.** `sine·reach ≤ ε` bounds how much the stand-off *varies* over the reach, not its value. Two non-adjacent caps standing off in (ε, Kε) over the whole reach are skipped, where neither claim holds. Under the claim reading: the All door over the region's cover. `AllNonzero` → the line misses the region (skip). `AllZero` → coincident within band (skip; a contact, not a line). Neither → the sine as a licence for the feet, refusing in band if unlicensed. The scope needs a `Reach::Region` (today a ball). |
| `offset_corner_graze` (`analytic_root`) | one point (root or iterate) | Positive: licence for `t = …/sine` and Newton's `g·d` step. Graze: `replace_face` skips the edge as a candidate. The corner refuses only if no other candidate covers the surface | Licence only. One inconsistency goes: the line×plane closed form escalates in band where the Newton path serves it as a graze. Under the licence reading both skip. |
| `solve_planar_corner` det | a triple of carriers, no point | Positive: Cramer. Else: "no triple … resolves this corner … they share a line or a plane" | Licence only, already from below. Zero and in band merge (today in band escalates per triple). The refusal stops claiming "share a line or a plane". |
| spline per-sample transversality (`feet_transversality`, the plane/curved×NURBS `per_sample`, `row_transversality`) | one point (a sample's feet) | Definite: the sample passes the Intersection class's gate. `min_sin` is reported only (production never divides by it; only tests read `min_sin_theta`) | A band verdict at a point (unsure; see below). The parked row's premise ("owed the span's reach from the sample, from below", recast as "which claim") falls away. The lever is `ssi::point_arm(κ, extent)`, the scale of the residual-to-distance licence, not a stand-off's arm. Whether the Intersection class's *whole-span* transversality is proved is a separate every-point question that the uniqueness tube (limb 3), not the samples, must carry. Check it in the row. |
| `line_pairs` `d` | every point of the face against the split plane | Zero → book rule ("the face lies in the plane": `AllZero`). Positive → pair along `d`'s line ("a section line exists": not in the plane) | **Agree with U2a (§3.2)**: `AllZero` keeps the book rule, `SomeNonzero` pairs, neither escalates. The licence for `UnitVec3::squared(d)` is a separate matter. The keys are order along the line, and rotating the projection axis by a small `δθ` moves a collinear set's key differences only at second order. So the order needs `d` only to be a direction, which `SomeNonzero` already ensures (unsure; not run). U2a's mutant "Positive from the spread restored" stays a mutant. |

## Bodies that newly refuse

- **Under this recommendation:** only `meeting_lines_hold`'s case, two non-adjacent axis-parallel caps standing off by between ε and Kε over the whole scope (a near-duplicate wall). Nobody writes that on purpose (likely). Some bodies newly *pass*: a nearly parallel pair whose meeting line is far outside the region, read today as Positive at `sine·reach > Kε` and run through the wall-region check, now skips by `AllNonzero`. Everything else is refusal wording, or an escalation becoming a typed refusal.
- **Under reading B as posed (every pose owed a claim):** every divisor needs an invented extent, a carrier and a known point. On straight edges out of a corner the numbers coincide with today's (PR 7948's "straight out of a corner" case: the far vertex's stand-off is exactly sine × length). The axial door's corners have arc and closed-seam arms (`offset_axial::corner_arms`), where a chord off the tangent ray is no point's stand-off. So offsetting ordinary revolved parts (lunes, partial revolves with arc rims) would newly refuse. Those are written naturally (likely, unmeasured). The spline lanes would need a known point of another surface across each sample, which nothing builds.
- **Under reading A as posed (claims never bind a pose):** `meeting_lines_hold`'s Zero arm keeps proving neither claim, and `line_pairs`' Zero keeps reading a face as in-plane from `|d|·spread` alone. That is the false-claim pattern PR 7948 retired for the split's `Oblique` and the boolean's `Apart`.

## Ratified text

- **Re-posing bullet** (main, `crates/geom-core/README.md`; written via PRs 7373/7507, agent-written and approved). Add one clause after "the formula divides only on the pose's definite arm", with the principle first and the means marked: *"Where the pose's arm only licenses the division it is the band's verdict on the divisor, held against the length the quotient is consumed over (read from below), and its failure is in band. Where an arm is acted on as where an extent's points stand, the pose is one of the claims over that extent and is decided as one."* This is Ev's call: it reads a ratified sentence, though it decides nothing PR 7948 did not.
- **PR 7948's sentence**, "Where none of the claims a verdict acts on is proved…". Optionally qualify it as "Where a verdict acts on claims and none is proved…", to close the vacuous reading. This is a clarification of Ev's approved text, so it waits.
- No other sentence has to change. "Zero and a definite sign are what one number decides" and "At one point the claims are the band's Zero and definite sign" already hold the licence and point cases. The pole-reach `R` clause is the licence reading's own statement of the consumption length.

## Alternatives weighed

- **A: every pose is a band verdict on one number.** Simple, and right for licences. It loses because it leaves the two sites whose arms really are extent claims proving neither claim. That is the exact defect class PR 7948 was ratified to end.
- **B: every pose owed a claim.** Uniform, but it types the wrong thing. A determinant of three normals is not a stand-off of any extent, so a claim has to be manufactured. On curved arms it refuses natural bodies, and it buys nothing on straight ones (the numbers coincide).
- **Make the three roles types** (a `Licence` from the divisor door; claims only from the claim doors; a point verdict a bare `Sign`). This is the final state the recommendation points at: a refusal could not be worded as a pose from a `Licence`, and an extent consumer could not take one. I'd do it with the clause, as the offset doors' unit, not as a separate fork (likely). Reversible: the doc clause and the types can be undone together.

## Confidence

- Recommendation: **likely**. Site readings (what each arm's consumer does): **sure**. They are read from the code on main @ `ce93c607ba`.
- `meeting_lines_hold`'s Zero under-proves: **sure** as arithmetic. Not reproduced with a body.
- `line_pairs` needing no licence beyond `SomeNonzero`: **unsure**. It is second-order reasoning, not run. If it fails, `line_pairs` keeps a licence beside the claim, and the recommendation stands.
- Spline samples are point verdicts: **unsure**. Whether the class certificate quietly relies on them for every point of the span is the parked row's to settle. If it does, that row is an every-point claim on a transversality function. That is not a stand-off, so the claims would need extending to cover it, and Ev would need to rule.

## For the orchestrator

- Nothing was built or run.
- I did not read the `analysis/` branches.
- `meeting_lines_hold`'s Zero arm is a defect off the question: file it as an issue under `oneround` (`crates/topo/src/offset_axial.rs`, `meeting_pairs`, the `offset_axial_meeting_line` decision).
- The closed-form vs Newton in-band mismatch in `analytic_root` is a nit for the offset unit.
