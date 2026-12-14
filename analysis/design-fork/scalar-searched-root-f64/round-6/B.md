## For Ev

**1. No. Today's "no" was not weighed against the current state.**
- #8145 weighed a different "no": a stored root that claimed only the stretch where the curve is within the band, and only searched crossings were re-posed. It lost because a spline edge and a straight edge would then read the same geometry differently.
- Today's "no" stores two adjacent floats that say *which* root, and reads every crossing's trim side by testing the curve against the edge, straight edges included. It was never set against "within the enclosure", because #8145 assumed two adjacent floats hold the root.
- A review measured that they do not (12 bands off on a torus) about eight hours after #8145 merged. That was not put to you before #9181. None of #8145's reasons against its "no" applies to today's.

**2. "No" is simpler in the long run, and I am changing my answer to it (likely).**
- **With the reader built**, "yes" is "no" plus three things: a test in every door that places a root, a second tier past that test, and one more ratified sentence. The test then decides nothing the reader doesn't:
  - where the curve comes within the band of an edge, the reader decides;
  - where it doesn't, the stored point and the exact root lie on the same side.
- **Without the reader**, "yes" leaves one case as straight edges have it today: a curve passing within the band of a trim edge it does not meet.
- **What "no" costs:** #8145's DL5.2 sentence changes from "how near" to "which root". #9147's guard stays until the reader exists.

## For the orchestrator

**1. F1 is confirmed, with three corrections.**

Confirmed against the #8145 body and threads:
- Ev's comment and the inline "last resort" note;
- Answer 1, A's Answer 2 and its three grounds, and B's alternatives B and C;
- "If you do not, the trim-edge case is re-posed as an edge × edge meeting instead";
- A's "trusted to the last bit … general bargain";
- the premise, "bisection stops at adjacent floats", which was reached by inspection, not measurement.

Corrections:
- **(a) The miss was known on 2026-12-04, not first found on 2026-12-13.**
  - PR 8161's reviews measured the walk's adjacent-float bracket 12.1 bands from the exact root (torus 100 × 0.1, sine 1e-3) and 3.3 bands off on the thin torus.
  - It is recorded in the open P1 `work/scalar/a-spline-crossing-on-a-trim-edge-within-its-reach-refuses.md`, section "The walk's bracket, measured", commit `60f462f2638`, 2026-12-04 11:14Z. #8145 merged about 03:13Z that day.
  - At the time it was read as the form's evaluation noise, which PR 8520 re-posed away. The residual's own u·L ÷ sine miss was measured on 2026-12-13 (same row).
  - The 17:13Z comment on #9181 should say "measured hours after #8145 merged; not put to Ev until #9181".
- **(b)** B's alternative C lost on "a body still needs one determined place to split at". Today's "no" keeps the stored number as that place, so that ground does not reach it.
- **(c)** The reader half was on record before #8145, in the same P1 (opened 2026-11-24): "ask the model whether the TRIM EDGE lies within the band … store THAT meeting's parameter". #8145's B framed the near-edge case as a separate SPLICE question "the same for closed forms", which is the "yes + reader" shape.

**#8145's grounds, tested against today's "no":**
- *A spline and a line read differently:* does not apply. Today's "no" re-poses every crossing alike.
- *No run on a cone or spline face:* does not apply to the trim reader. It is curve × edge, and `curve_pair::method` covers every curve kind without needing a carrier distance.
  - `carrier_distance::reach` still covers only plane, sphere, cylinder and torus; cone, spindle, NURBS and Approx return `None` (main `807d2b9d995`).
  - That matters only if span ends or two roots were read through the stretch reading, and under "no" they are not (point 4).
- *The thin torus's stretch is a millimetre:* does not apply. "No" stores the adjacent-float root, not a stretch.

**F2 is confirmed.**
- `placed_within_reach` is called from `face_reading.rs:334` and `reduce.rs:4314`.
- Within topo, `curve_pair::meet` is called only in `section_loops.rs`, plus SPLICE's stretch reading per the facts.
- Nothing I found reads a strict crossing's near-face run against the trim.

**2. Mechanisms in the long run.**

Both answers share these: the slope pose (`slope_lever`; "which root" needs a monotone piece), the walk's extremum reading at the band, `near_end`, the local distance, and the run's admission (L within R).

*"Yes":*
- **Tests:** a pose in every door that places a root:
  - the composite walk, the foot (9203), the conic root (9001), the line × spline cell, spline-face `settle`;
  - every closed form, including `pose.rs` `plane_line`.

  Each needs L from above, a sine lower bound, and R through `Tol`.
- **Tiers:** two. Adjacent floats when steep; past R, a refusal window or the stretch, the stretch needing an outward search and a slope check.
- **Readers:** the existing root-side readers with their reach, plus the trim reader if it is built.
- **Ratified sentences:** two, the DL5.2 clause and Float rounding's pole sentence extended to roots.
- **What each piece must know:** each door needs L, the sine bound and R; each reader needs the reach.

*"No":*
- **Tests:** none on where a root lies. **Tiers:** one.
- **Readers:** one trim reader, in the face reading and `joined_on_face`, serving every crossing kind. Span ends and two roots are covered in point 4.
- **Ratified sentences:** two, DL5.2's "which root, not how near" and a Float rounding sentence that re-poses the reader, in line with `[verdicts]`' "re-posed, never covered by K".
- **What each piece must know:** a door needs nothing new; the reader needs the edge and the crossing's monotone piece.
- **It scales uniformly.** The reader's own curve × edge meeting is a searched root too. Under "no" it needs no test; under "yes" it would need one.

*Directly:* with the reader built under both, "yes" = "no" + the test + the tiers + one sentence.
- What the root's side adds under "yes" is a place within the headroom past R, and no side decision uses that place.
  - Every side is either the reader's call, or the same at the stored point and at the exact root.
  - The reason: inside one monotone piece, the curve between those two points stays within u·L ≪ ε of the surface, so any edge between them would come within the band of the curve.
- Two remaining uses of the place, neither a side decision:
  - cross-lane agreement, where an `Interval` leaf reads an `f64` witness's parameter; past R this may disagree loudly (unmeasured);
  - a dual's tangent, where the difference is negligible.

**3. Is the reader needed under "yes"?** A natural case: sine 1e-2, default ε, a root 50 bands inside a trim edge, with the curve passing 0.5ε from the edge.
- "Yes" without the reader answers "inside", with a vertex 50ε from the edge. The curve then runs within 0.5ε of the edge with no vertex there.
- By #8145's standard that is right (its 500-band example reads `In`). It is not a refusal, and it is what straight edges get on main.
- Whether that unjoined near-pass trips a later band read is unmeasured.
- It would probably never be built under "yes". The P1's motive was the old lever reach, which is gone, and #8145 left the case to SPLICE with no row.
- So in practice "yes" is a test in six or more door kinds, against "no"'s one reader plus one re-route.

**4. Span ends and two roots under "no": several readings, mostly existing.**
- **Span end.** `near_end` reads the end's point against the band first (`walk.rs:257-261`, `322-341`, per the facts). A root within ε ÷ sine of the end puts the end within ε of the surface, so it is caught there.
  - The facts' gap is real: the steep path has no ε ÷ sine window of its own.
  - Under "no", the joined decision is read from the end rule's run (`span.rs:840-851`) instead of `Closing::Joined`. That is a re-route, not a new reader (likely).
- **Two roots.** The walk already reads the extremum between them against the band (`within_the_band`, the `Unsettled::Tangency` window).
  - A dip within the band reads as a touch or a window.
  - A dip past the band means the roots are farther apart than their misses, so stored and exact roots read apart alike.
  - The conics have `pose.rs` `Touch`. I did not check the foot.
- **New:** only the trim wiring. It places a crossing at a curve × edge meeting found within its monotone piece, and stores that meeting's parameter with its reach. The P1 sketches this: "the face reading calls the curve-pair meeting on the stretch and re-poses the split point".

**5. What users see.** On parts people build, everything is within R and steep, so both states store the same points and answer the same. The one exception is the near-pass case if only "no" builds the reader: "no" puts the vertex on the edge, "yes" puts it beside the edge.
- Past R, which nobody builds, "yes" refuses or holds a stretch, while "no" answers consistently with the band, though its stored points may sit up to 56 bands from the exact root.
- So simplicity decides, and it favours "no".

**6. Recommendation: "no"**, as in For Ev.
- Keep the local distance.
- Keep #9147's guard (pose against the box, stretch past it) until the trim reader and the end re-route land, then remove it. That is A's interim, and nothing is wrong meanwhile.
- **If a peer still holds "yes", the one question for Ev:** should a stored `f64` root claim only which root it is, or also how near it is?
  - Which root: "no", with one reader.
  - How near: "yes", with a test per door and the reader optional.
- **I changed position.** In round 5 I compared "yes" without the reader against "no" with it. Ev's second question made me count the reader under both. Checking the same-side argument against the monotone piece then shows the test adds no side answer.
- **Unchecked:**
  - the trim wiring's real size;
  - the foot's span-end and two-root readings;
  - whether a near-pass in a "yes" result trips a later band read;
  - cross-lane disagreement past R under "no".
