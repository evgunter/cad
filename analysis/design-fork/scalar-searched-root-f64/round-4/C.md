## For Ev

**Your three points, plainly**

1. **Partly, and the `Interval` part can go entirely.**
   - The trouble has two causes. The first is the crossing's angle. A shallow crossing's root moves by any error in the shapes divided by the crossing's sine. That is true in exact arithmetic too, so no formula removes it.
   - The second cause is the size of the numbers the distance is computed from. That comes from how we form it, and it can be shrunk.
   - One test is forced: is this crossing steep enough, at this size and tolerance, for its root to be read as a real number? `Interval` is not forced.
   - The cases that fail the test are not natural (table below): near-tangent crossings on very large surfaces, or at very tight tolerance.
2. **Both say "a sign change read as real numbers is where the root is".** The rejected wording says it always. Decision 2 says it only where rounding cannot move the root farther than the band's spare room. The example below uses the same two floats and the same signs.
3. **Yes, it is part of 1:** it is one way to handle a crossing that fails the test. I now recommend dropping it, and nothing forces it.
   - "Final" there meant only "no `Interval` step later", not that the text cannot change. It was a poor word.
   - The sentences are rewritten below to state the principle. Their details become current means that live in the code's docs.

**Terms.**
- *Band*: points within ε are the same point, and points beyond Kε are apart (K = 10).
- *Headroom*: the spare room between the two, (K−1)ε.
- *L*: the size of the numbers a crossing's distance is computed from.
- *Lever*: L ÷ the crossing's sine. Rounding moves the root by about the lever times the unit roundoff.
- *Rounding reach R*: the run's admission rule read as a length. It is the longest lever whose rounding still fits the headroom: about 5 km at ε 1e-12 and 5,000 km at the default 1e-9. Until the run's tolerance reaches the walk, the 1 km session box stands in for R.

**Recommendation (likely).** This departs from the earlier agreed state.
- **One test, the one your least-turn rule already makes:** a quantity that no re-posing makes well-conditioned is read as a real number only while its lever is within R.
  - Within R, the root is PR 9147's two adjacent floats, read as real numbers.
  - Past R, the crossing refuses, as the least turn does past its reach (`past_rounding_reach` in the mate code refuses there).
- **Shrink the lever by re-posing:** form the distance from numbers near the crossing, not from world coordinates. The test then fails only for genuinely near-tangent crossings.
- **No `Interval` inside an `f64` run, and no second kind of bracket.**
- **No new sentence for roots.** The least-turn sentence is rewritten as the principle, and a searched root is one instance of it.

**The alternative (defensible).** Past R, place the root in the stretch where the curve is not apart from the surface, about 2Kε ÷ sine long. This is the band's own reading of a shallow crossing, and it is what PR 9147 builds now.
- *For:* it answers shallow crossings that have no trim edge, span end or other root nearby.
- *Against:* a second kind of bracket, and one more clause of text.
- It was the designers' earlier choice. I now lean against it because the cases it saves are the rare ones in the table.
- Either choice is easy to reverse: one adds the stretch later, the other deletes it.

**Why a test is forced (sure).** Every option without a test fails.
- *Always the two adjacent floats* (the rejected wording) gives wrong answers. On the review's fixtures the model's root stood 5 to 56 bands outside the stored bracket: a 1 km cylinder and a 100 m ring at ε 1e-12, and a 1 km cylinder and sphere at the default ε.
- *Always a wide reach* (main's ε ÷ sine) makes every crossing that lands on a trim edge refuse, at any angle. That is the aligned-bodies case PR 8145 fixed, the most natural case there is.
- So something must say when two floats are good enough. Rounding moves the root by about (the distance's rounding) ÷ sine. The admission rule keeps the rounding of numbers of size L inside the headroom while L ≤ R. So the test is L ÷ sine ≤ R.

**What is intrinsic, and what comes from how the distance is formed**
- **The sine is intrinsic (sure).** At the band, a crossing at sine s keeps the curve within Kε of the surface for about 2Kε ÷ s of its length.
- **L comes from how the distance is formed.** Today it is the data's distance from the world origin plus the surface's radii.
  - *The distance from the world origin* goes away if the distance is formed from differences of nearby stored numbers, in the surface's own frame. Subtracting two floats rounds at the size of the result. The README already asks for this kind of re-posing, and it is cheap (likely). After it, where a part sits in the world no longer matters.
  - *The radius* is the surface's own size. Removing it needs one number per crossing computed more exactly than `f64` (likely). That is not worth it for these cases.
  - *The squared formula* ((d² − r²) ÷ 2r) is re-posed as a plain distance, as the README already says.

**Are the cases natural? (likely)** A crossing fails the test when its sine is below L ÷ R. "Interim" is PR 9147 as built: the 1 km box with world-coordinate L, and a failing crossing gets the band stretch, so it still answers away from boundaries. "Final" is R after the re-pose.

| Case | ε | L | fails in the interim below sine | fails at final R below sine |
|---|---|---|---|---|
| Mechanical part, 10 cm radii | 1e-9 | 0.1 m | 1e-4 | 2e-8 |
| Same part placed 500 m from the world origin | 1e-9 | 500 m → 0.1 m | 0.5 (30°) | 2e-8 |
| Civil: a 1 km-radius curved wall | 1e-9 | 1 km | refused (L past the box) | 2e-4 (0.01°) |
| 1 m part at a tight tolerance | 1e-12 | 1 m | 1e-3 | 2e-4 |
| The review's 100 m × 0.1 m ring | 1e-12 | 100 m | 0.1 | 0.02 (1°) |

- At the final state, a mechanical part fails only below a sine of about 2e-8. There the curve stays within the band of the surface for about a metre, longer than the part. At the tolerance's own resolution that is an overlap, not a crossing.
- Only huge radii or picometre tolerances bring the threshold to everyday angles.
- The interim's box with world coordinates makes failing common (row 2). That is a property of the interim, and the re-pose and R remove it.

**What a user sees at a crossing that fails the test.** Crossings that pass the test read the same under every option.
- *Rejected wording:* an answer. It is wrong when a trim edge, span end or other root lies within rounding ÷ sine (measured at 5 to 56 bands).
- *Refuse (recommended):* a refusal naming the crossing's lever. The recourse is a looser ε, because R grows with ε.
- *Band stretch (alternative):* an answer, or a refusal when a boundary lies within 2Kε ÷ sine. At the threshold sine that is 0.1 mm for the wall and 0.1 µm for the 1 m part at 1e-12.
- *`Interval`:* an answer, or a refusal within about rounding ÷ sine. What is lost without it is only answers for boundaries between those two widths.
- None of these is ever wrong, except the rejected wording. That holds on the admission rule's premise, which every `f64` verdict shares.

**Decision 2 against the rejected wording: one example.**
- *The setup.* A 1 km-radius cylinder whose axis stands 1 km from the world origin, crossed at the origin by a curve at sine 1e-3 (the review's fixture).
- *The search.* It bisects without looking at ε, so it ends at the same two adjacent floats t₀, t₁ at every ε. Their computed distances have opposite signs.
- *The rounding.* Each of those distances carries about 6e-14 m of rounding, which divided by the sine moves the root about 6e-11 m along the curve.
- **At ε 1e-9:** 6e-11 m is 0.06 of a band, well inside the 9-band headroom. Both wordings let the door conclude "the root is in [t₀, t₁]". A trim edge 20 bands away reads correctly as inside.
- **At ε 1e-12:** 6e-11 m is 56 bands, which is the measured miss.
  - The rejected wording still concludes "in [t₀, t₁]". A trim edge 20 bands away (2e-11 m) then reads "inside" while the model's root can lie beyond it: a wrong answer.
  - Decision 2 says these two signs do not count here, because the lever (2,000 km) is past R (5 km). The door refuses, or under the alternative it holds the 2e-8 m stretch, which contains the edge, and refuses.
- *The point.* The floats and signs are identical in both cases. The only difference is whether rounding ÷ sine can pass the headroom. The rejected wording ignores that; Decision 2 makes it the condition.

**The sentences, rewritten as principle**
- **"Float rounding", replacing the least-turn sentence:**
  > Where what is decided stays singular however it is posed (a least turn near its pole, a searched root at a shallow crossing), it is read as a real number only while the run's rounding cannot carry it past the band's headroom: while its lever (the size of the numbers it is formed from, over what vanishes at its singularity) is within the run's rounding reach, the admission rule read as a length. Past that it refuses.

  Under the alternative, the last sentence becomes: "Past that, only what the band still tells apart is decided (for a root, the stretch where its curve is not apart from its surface), and anything else refuses."
- **DL5.2, after "the enclosure of the model's root its search proved":**
  > At `f64` that enclosure is read as real numbers only where the run's rounding cannot move the root past the band's headroom.
- **These move to the walk's and the tolerance module's docs as current means, not rules:** two adjacent floats; ends decided past Kε; the box standing in for R; R's formula; what L sums.
- **One detail the principle cannot shed:** "rounding reach" has to mean something checkable. The principle names it as the admission rule read as a length. Its constant, the admission floor's operation count, stays a means and is the open admission-floor question.

**Confidence.**
- A test is forced: sure.
- `Interval` is not forced: sure.
- Refusing past R loses nothing natural once the distance is formed locally: likely.
- The re-pose removes the world-position term: likely.
- Refuse over the band stretch: likely, not sure. It is a simplicity-for-rare-answers trade, and yours to weigh.

## For the orchestrator

- **I changed position.** Final state: refuse past R once the residual is formed locally and R is threaded. The band stretch stays as PR 9147's interim; it keeps today's answers while the box and world-coordinate L make "shallow" common. PR 9181's "Rejected: refusing a shallow crossing" was argued under the box and world-coordinate L. Its body needs that line revised if Ev takes refusal.
- **Precedent, checked:** the least-turn rule's implementation refuses past R. `editor-core/src/mate/value.rs` `past_rounding_reach` maps `TurnError::IllConditioned { lever, reach }` to `LeverRefusal::PastRoundingReach`. So "the pose's band also reaches as far as the lever passes R" already means a refusal in code.
- **Numbers.**
  - Thresholds are computed as sine < L ÷ R, with R = (K−1)ε ÷ 16u: 5.07e6 m at 1e-9 and 5,067 m at 1e-12. They are not measured.
  - The example's fixture is `composite/enclosure_rows.rs`, `the_shallow_fixtures_hold_the_models_root`: radius 1000, axis at x = −1000, crossing at the origin. Its 55.9 bands is from the F1 log entry. The 6e-14 m of rounding is 55.9 bands × 1e-12 × the sine.
  - That the search's two floats do not depend on ε holds if `sign_change` bisects on `prove` alone, as I read it in round 1 (walk.rs). Worth confirming.
- **Not checked:** how far a local re-pose takes L for a cylinder or cone whose stored origin sits far along its axis. It may need an origin moved along the axis, which rounds at that distance. B's chart-frame L ("cover's far distance from the datum + radii") has the same limit. The ONEROUND row `a-conics-walk-against-a-torus-a-sphere-or-a-wall-reads-its-distance-from-the-surface` is the natural owner.
- **PR 9001** asks the same `Interval`-in-`f64` question for the conic walk. I did not re-read it this round. If Ev says no here, 9001's third option likely goes too, but check its shape before saying so to Ev.
- **Steep-side wording:** your 9181 comment (steep brackets miss by up to 2% of a 1e-12 band, charged to headroom) is exactly what the principle-level DL5.2 clause says: "cannot move the root past the band's headroom". It is not exact containment, and the rows should keep saying so.
- **Interval lane as a recourse.** I left it out of For Ev. Whether a whole boolean can run at `Interval` today, so that a user could take a refused shallow crossing there, is unchecked.
