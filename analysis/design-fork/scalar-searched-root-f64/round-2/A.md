## For Ev

**I moved on the shallow side: place the root with a bracket that holds it; do not refuse.** This replaces my first report's recommendation for crossings whose lever is past the rounding reach R. Everything the three reports agreed on stands.

**The state I would put to you (likely).**
- **Pose first.** A crossing's lever, L ÷ sine, is decided against R before its root is read.
- **Steep (lever inside R):** PR 9147's adjacent-float bracket, read as real numbers.
- **Shallow (lever past R):** the root is still placed. Its bracket's two ends are parameters where the surface's distance reads definitely past the band (beyond Kε) on opposite sides. That bracket is the reach. It is about 2Kε ÷ sine long. Readers answer for all of it or refuse, as they already do.
- **Past everything (L itself past R):** refuse as a kernel limit. Here even a sign past the band is not the model's.
- **Later and additive, if you allow it:** the shallow bracket's ends are proved at `Interval` instead, which shortens it to roughly rounding ÷ sine.

**Why I moved.**
- My refusal throws answers away. The least turn refuses past R because nothing downstream can carry the error. A crossing's readers already carry a reach, so a wide honest bracket costs a refusal only where a trim edge, a span end or another root lies inside it.
- It refuses a class main answers: every shallow crossing away from a boundary. At ε 1e-12 that is sines below about 2e-4 on a 1 m part and below 0.2 on a 1 km part.
- My objection to the `Interval` read ("every `f64` root would account for rounding") does not hold once the pose gates it: only shallow roots pay. Your own words on PR 6329 cover that side ("if we actually want it accounted for then we can just use interval").

**What is still open between the three answers** is only how the shallow bracket's ends are shown:
- **At the band** (my lean for the first build). It rests on the admission rule alone and adds no new sentence. It is about 20 times main's old reach (main used ε ÷ sine), so shallow crossings near a boundary refuse somewhat more often than on main.
- **At `Interval`.** Much tighter, so it answers more. It puts an `Interval` evaluation inside an `f64` run at shallow roots. PR 9001 already tells you it does the same at one root, and one report says the spline-face door does it everywhere (I did not verify that).
- The second replaces the first without changing readers, the door or stored data. So the order is sequencing; whether `Interval` may be read there is yours.

**One condition on the band bracket (sure on the arithmetic).** A sign read past Kε is the model's sign only if the distance's own rounding fits the headroom. The admission rule promises that for a short chain. The composite's distance is not one: it is a rational spline evaluation at degree p, then the surface's form. So the test must count the chain: (chain's rounding units ÷ 16) × L against R. That count is a dimensionless factor of the reading, and CONIC's open PR 9160 already writes its inequality this way. Without it the band bracket is unsound near the smallest admissible ε.

**What is yours to rule.**
1. One sentence in "Float rounding", under "Re-posing, never charging": *"A root's place along its curve is its residual over the crossing's sine, so that sine is a pose decided first, on the lever of the numbers the residual is formed from; past the rounding reach the root is placed only with a bracket whose ends are decided at the band."* The first half applies text you ratified. The second half is new, because that text only says the pose's band "reaches as far", not what a stored root does there.
2. Optionally: *"…or proved at `Interval`"*. This is the same permission PR 9001 asks for, and one ruling should serve both.
3. DL5.2: "the enclosure its search proved" gains "at `f64`, a sign change read as exact is that enclosure only on the pose's definite side".

**Confidence.** The agreed pose: sure. Placing rather than refusing: likely. Band bracket first, `Interval` later: likely. The chain-count condition: sure in principle; the count itself is unmeasured.

## For the orchestrator

**1(a). B's bracket** is sound only with the chain-count condition above, plus the third tier (L past R refuses). With both, I accept it.

**1(b). C's `Interval` read** is acceptable once gated by the pose. Uniqueness of the root inside the bracket still rests on `spline_composite_slope` proved at `f64` on the form. An `Interval` sign change proves an odd count of roots, not one. Check whether the builder must also prove the slope at `Interval` over the bracket.

**1(c). My refusal** is withdrawn as the final state. It remains the fallback if neither bracket can be built.

**2. The lever L: I take C's definition.** It is where the numbers are formed. `walk::closed` evaluates `net.eval(t)` in world coordinates, then `implicit_residual` subtracts the surface's datum and compares against its radii. So:
- L = (largest world-origin norm of the piece's control points) + (norm of the surface's datum point) + (its radii: r for a sphere or cylinder, R + r for a torus).
- It is read from above with no search: a spline point lies in the hull of its control points.
- Multiply by (chain units ÷ `SHORT_CHAIN_ULPS`).
- The sphere and cylinder residuals are the squared form over 2r. Near the surface its rounding is still about u·L. That form is already listed as owed a distance form in ONEROUND's census.
- PR 9160's `span_reach` (`|origin| + extent`) is the same quantity for lines and conics. There should be one helper, with a spline arm, shared by both programs.
- For a closed-form root it is the same rule: L is the sum of the magnitudes differenced in the numerator (curve point, surface datum, radii), and the divisor in the formula is the sine. For a line × plane that is `L / |n·dir|` against R.

**3 and 4, with the plumbing fact folded in.**
- I confirmed that no `Tol` reaches the composite: `composite::method(span, surface, band)` is called from `cross::cross(span, surface, band)`, and neither file names `Tol` or `rounding_reach` at head `4c9c76dfdd`.
- **9147 should land with the pose read against the session box in place of R, and the band-decided bracket on the shallow side.**
  - It needs no threading. The box is a constant, a listed `Lever` source, and a lower bound on R for every admitted run ("a run is admitted exactly where R is at least the box"). So it is conservative, never unsound, and not a second home for the tolerance.
  - Its cost: on a 1 m part, crossings below a sine of about 1e-3 take the wide bracket at the default ε. They still build away from boundaries, as on main. The aligned-body landings PR 8145 was for are steep and keep the PR's reading.
  - Box to R is then a one-line tightening when a `Tol` arrives. That is sequencing.
- I would not have 9147 compute R off the band as PR 9160 does. That would be a third party to a conflict two orchestrators have not settled. If 9160's door is ruled in, the swap is equally small.
- I would not have 9147 keep main's `zero × lever` reach as the interim. It is nearly the same bracket, but it covers the miss by coincidence rather than by a decided sign.
- **SCALAR should not build the threading itself.** It touches 12 production callers and about 70 test sites on other programs' ground, and it duplicates a half-built branch. Ask ONEROUND to cut the threading out of `oneround/conic-distance-walk-wip` as its own PR: it does not depend on Ev's answer to PR 9001. SCALAR could take that unit if ONEROUND hands it over.

**5. Is it Ev's?** The pose and the box interim apply ratified text, so 9147 can land with them without a ruling. Ev's part is the three sentences above, on an `[ev]` PR cross-linked to 9001.

**Measurements (not run).**
- The composite's chain count at each degree in use.
- How many suite rows fall on the shallow side under the box interim at each ε in CI's matrix, and how many of those refuse against main.
- The built body with a wrong `OnEdge` at 55.9 bands.

**Not read.** PRs 8299, 9022, 8315 and 9005 beyond their titles in the fact note. If PR 8299's "nothing at `f64` holds a rounding bound" is ruled strictly, check that the chain-count factor is not read as a held bound. PR 9160 already depends on that reading.

**Split or agreed?** I expect agreement on pose, placing rather than refusing, the lever, and the box interim. The one thing left for Ev is whether the shallow ends may be proved at `Interval`.
