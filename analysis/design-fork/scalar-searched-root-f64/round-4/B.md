## For Ev

**Recommendation (likely).** Some split has to stay. It can be made rare, though, and stated as something already ratified rather than as a new mechanism. Three changes to PR 9181:
1. **Compute the residual relative to the surface's own reference point**, not the world origin. The residual is how far the curve sits from the surface. The reference point is the surface's centre or a point on its axis. This removes the part of the trouble that comes from how we compute. At the default ε, what is left does not come up in geometry people design.
2. **State the grazing case as the tangent pose that "Float rounding" already ratifies.** A crossing too grazing for f64 to place counts as a near-tangency. The kernel answers it the way it already answers a touch: with the stretch of curve that lies within the band. That is one pose and no new concept.
3. **Never use Interval for this inside an f64 run.** Nothing forces it. I also withdraw "the band bracket is final". The text should state the principle; how the stretch is found is a current means.

**Your three points, plainly.**

1. *Can it be better conditioned? Are the failing cases natural?* Partly yes. In the recommended final state they are mostly not natural. Today some are, because of the box stand-in and world coordinates (table below).
   - A crossing's place along a curve is (error in the residual) ÷ (sine of the crossing angle).
   - **The sine belongs to the geometry.** Where a curve grazes a surface, the crossing moves a long way when anything moves a little. No reformulation removes that. It only changes the angle below which f64 can no longer place the point within the band. So some grazing case always needs a second answer. (sure)
   - **The residual's error is ours.** It is f64 rounding: about 1e-16 × the size of the numbers carried. Today those numbers include the part's distance from the world origin, because the curve is evaluated in world coordinates.
   - Subtracting the surface's reference point from the curve's control points first removes that distance. A subtraction rounds relative to its own result, so this costs almost nothing. What remains is the part's own size plus the surface's radii. (likely)
   - Extended precision (double-double) would shrink the error about 1e16-fold. But it puts a second kind of arithmetic inside f64 runs, the same kind of thing as Interval, and it only moves the angle. I don't recommend it here. (likely)
2. *What is the difference from the rejected wording?* The rejected wording trusts every sign f64 reads. The proposed one trusts a sign only where f64's rounding cannot have flipped it. The worked example below uses the same floats and the same signs and reaches different conclusions.
3. *Is it the same as 1? And "final"?* Yes, it is the same question as 1: one more way to handle the grazing case, by proving a narrower stretch with Interval. It is not forced. Without it no answer is wrong; a grazing crossing that lands very near a trim boundary refuses instead of answering. You are right about "final": it should not have been written.

**Terms**
- **ε, the band:** within ε is the same point; beyond Kε is apart. K = 10 and the default ε is 1e-9 m. The **headroom** is (K−1)ε.
- **Rounding reach R:** the largest lever for which the run's admission says f64 is accurate enough. R is 5,000 m at ε 1e-12, 5e6 m at 1e-9, and 5e9 m at 1e-6.
- **Today's stand-in for R** is the session box: 1,000 m at every ε, until R is passed down to the search (ONEROUND's work).
- **Lever:** L ÷ sine, where L is the size of the numbers the residual is computed from. Today L is distance from the world origin + part size + radii. After change 1 it is part size + radii.
- **Steep:** the lever is within the reach. **Grazing:** the lever is past it.

**The final state I recommend**
- The residual is computed relative to the surface's reference point.
- The pose is decided first. A crossing whose lever is within R is transversal; otherwise it is treated as near-tangent.
- A transversal crossing's root is read as a real number (two adjacent floats, as for any f64 value).
- A near-tangent crossing is held in a stretch of curve whose two ends the run shows are apart from the surface, with the one crossing inside. Readers read that stretch as the crossing's reach, as they read a touch's in-band arc today. On main, every composite crossing is already held this way.

What this makes true:
- No stored crossing lies outside its stated reach at any admitted ε. (likely)

What it still allows:
- A typed refusal where a grazing stretch meets a trim boundary or another crossing. At the default ε the stretch is about 2Kε ÷ sine long: 2e-8 m at sine 1, 2e-5 m at sine 1e-3.

Reversible: yes. How the stretch is found can later be narrowed with no design question.

**Simpler alternative: refuse past R**, as the least turn already refuses an ill-conditioned turn.
- For: one sentence fewer, and nothing has to read a grazing stretch.
- Against: until R and change 1 are both in, it refuses ordinary crossings on parts away from the origin (table below). After both, it refuses only geometry that is tangent by intent and off by a hair.
- I lean to the stretch, because readers already read touches as stretches, so it adds no new kind of reader. (likely)

**Which situations make a crossing grazing.** A crossing is grazing where sine < L ÷ reach. ε is the default unless stated. The last two columns give the sine below which crossings are grazing.

| Case | L today / after change 1 | Today (box) | Final (R, after change 1) |
|---|---|---|---|
| 0.1 m bracket at the origin | 0.1 m / 0.1 m | sine < 1e-4 | < 2e-8 |
| the same bracket 500 m out (an assembly, a site) | 500 m / 0.1 m | < 0.5 (30°) | < 2e-8 |
| imported spline fitted to a cylinder within 1 µm (crossings at sine ~1e-4) | 0.1 m | borderline | steep |
| 1 km structure (a plant, a building) | 1e3 m | every crossing | < 2e-4 (0.01°) |
| 1 m part at ε 1e-12 (precision work) | 1 m | < 1e-3 | < 2e-4 |
| 1 km part at ε 1e-12 | 1e3 m | every crossing | < 0.2 (11°) |

How common each row is (likely):
- The first three rows are everyday.
- A 1 km structure at the default ε is occasional.
- ε 1e-12 is a deliberate user choice.
- A 1 km part at 1e-12 asks f64 for 15 digits, near the edge of what a run admits.
- The 1000 km parts a review measured are outside any admitted run.

What the user sees under each option (sure on the mechanism):
- **Rejected wording:** always an answer. The answer is wrong by more than the band where 0.5 × 1e-16 × L ÷ sine exceeds the headroom.
  - On a 1 km part at 1e-12 that happens below sine 6e-3; at sine 1e-3 it is 56 bands off, as measured.
  - At the default ε it happens below sine 6e-6.
- **Recommended state:** an answer, or a typed refusal where a grazing stretch meets a boundary. Never a wrong answer.
- **Refuse past R:** an answer when steep, a refusal when grazing.
  - Today that includes the 500 m row below 30° and every crossing on a 1 km structure.
  - In the final state it is only hair-off-tangent geometry and large parts at tight ε.

**Worked example (decision 2).** A curve crosses a 1 km cylinder at sine 1e-3. Take two adjacent floats t₀ < t₁ of its parameter.
- f64 rounds this residual by about 1e-13 m.
- The model's true crossing is 5.6e-11 m further along the curve. The exact residual is about −5.6e-14 at both floats, smaller than the rounding.
- f64 reads −4e-14 at t₀ and +3e-14 at t₁.

At **ε 1e-12**:
- *Rejected wording:* "a sign change read as real numbers" holds the root. The door concludes the root lies in [t₀, t₁] and stores it there, 56 bands from the model's crossing. A trim edge 3e-11 m away is then read on the wrong side: **a wrong answer**.
- *Proposed wording:* the lever is 1e3 ÷ 1e-3 = 1e6 m, past R = 5,000 m, so those two signs do not count.
  - The door searches outward to where the residual reads beyond Kε = 1e-11 m, which a 1e-13 rounding cannot flip. That is about 1e-8 m on each side.
  - It stores the crossing held in that 2e-8 m stretch. The same trim edge falls inside the stretch: **a typed refusal, not a wrong side**.

At **ε 1e-9**, with the same floats and the same signs: R = 5e6 m covers the 1e6 m lever, so the signs count under both wordings. The 5.6e-11 m miss is 0.056 of a band, and both wordings are right.

**Decision 3 (Interval).** It is part of question 1.
- **What is lost if Interval is never allowed:** a grazing crossing's stretch stays about 2Kε ÷ sine long instead of about 1e-16 L ÷ sine. Grazing crossings near trim boundaries refuse more often. No answer is ever wrong. (sure)
- **What Interval would add:** after change 1 and R, a grazing stretch at the default ε is one where the band already treats the curve as touching the surface along a visible length. Interval would only say *where* inside that length the sign changes, which is finer than the band can resolve. (likely)
- **Nothing forces it.** If that precision is ever wanted, it belongs with PR 9001's double-double question, weighed together.

**The sentences, rewritten as principle**
- **DL5.2** (replaces 9181's sentence): "At `f64`, a sign the search reads counts toward that enclosure only where the run's rounding cannot have flipped it, as "Float rounding" decides."
- **Float rounding** (replaces 9181's sentence): "A crossing's place along a curve is such a quotient: its residual over its sine. Its residual is formed so that its rounding scales with the numbers the crossing depends on, not with where the part sits. Where that quotient's lever is within the rounding reach, the crossing is transversal and its root is read as a real number. Past it, the crossing is in the tangent pose's band. Like a touch, it is held in a stretch of the curve that its run shows apart from the surface at both ends and holding the one crossing, and that stretch is its reach. How the stretch is shown is a means; a narrower showing decides nothing new."
- These sentences no longer name the bracket's form, the slope test, Kε, the box, or the reference point. Those are current means and belong in code docs.
- **Where a detail cannot go:** the principle needs "the rounding reach" by name, because it is the one place the run states what f64 can vouch for. Its formula and constants are means. "Apart" is the band's own word, so the principle keeps it, but not "Kε". (likely)

## For the orchestrator

- **Positions changed since round 3**
  - I withdraw "final" for decision 3, and I withdraw the bracket's form from the text.
  - Change 1 (computing the residual about the surface's datum) is new. It is local to SCALAR, in the walk's residual. It cuts the box's penalty on parts away from the origin before Tol is threaded.
  - The tangent-pose reading is the ratified clause from fork 270, approved by Ev on PR 6964 ("the pose's band also reaches as far as the quotient's lever passes R"), applied to transversality.
  - Evidence the stretch answer already exists: `pose.rs` `Touch{arc, reach}`, and main's `Held::Stretch` ("the stretch on which a point reads ON about the crossing"), which every composite root took.
- **Correction to my own earlier notes:** the squared residual form is *not* a contributor at the root. With |w| ≈ r, (|w|²−r²)/2r rounds by about 2u·r, the same as a distance form, so drop it from the "formed" list. The ratified "a squared residual over a small 2r" concerns |w| ≫ r, not this root.
- **Claims I did not check**
  - The cost of translating the control net before `net.eval`. I assumed one subtraction per control point per search, with the walk's form rows already in the chart frame (from my round-3 read).
  - Whether a spline carrier has a tangent pose of its own. I read `pose.rs` only for its conic and line touches.
  - Whether re-minting a plane or cylinder datum that sits far from its part belongs at the doors that store forms. That question goes to ONEROUND's floor fork ("held about a point of its piece") and to `work/oneround/site-rounding-charges-owed-a-re-posing.md`.
- **Owed if Ev leans to "refuse past R":** a count of how many of F1's grazing rows turn steep once L is local (13 at 1e-9 and 19 at 1e-12, measured with the box and world L), plus one imported fixture.
- **Closed forms share the class:** `pose.rs` `plane_line` (`mid − at_mid/lead`), and the conic doors whose root-slack charges ONEROUND is removing. Check the rewritten Float rounding sentence against them before it lands.
- **Decision 3 and PR 9001's decision 1 are the same kind of thing for Ev** (a second arithmetic inside f64). I suggest answering them together.
- **9147's interim is unchanged by this report.** The 1000 km refusal stands, since those runs are not admitted.
