## For Ev

**The decision.** Is a tangent joint's place along its leg something a claim consumes (so it is banded like the least turn), or a selection (so only the fillet's shape is held)?

**Recommendation, unchanged from round 3: a selection. The joint is promised as a point of both curves, and along them only to the stretch where they agree within ε. Fit and reach read the centre; ρ has no band at the rounding reach.** Confidence: **likely**, and narrowly: one of my round-3 reasons fell this round and one fact against this state fell with it.

Terms.
- **ρ**: a circular leg's signed offset radius, R ∓ r; the fillet's centre P is |ρ| from the leg's centre O.
- **Joint**: the stored tangent point, O pushed out along P − O to the leg.
- **Slide** Δ: how far one rounding of P moves the joint along the leg. Measured between two frames: at most 1.4e-15·scale·R/|ρ|.
- **Rounding reach**: `Tolerance::rounding_reach`, the longest lever whose rounding fits the headroom (K−1)·ε, charged at the whole session box.
- **Selection**: the kernel's word, in `RigidMotion::least_turn_selected`, for a value "whose rounding no claim consumes"; it "owes it none".

**1. What moved me, and what is answered.**

*My round-3 reading of the README is answered, and I withdraw it.* I said the words "where what is decided is singular at that pose and no re-posing removes it" cover verdicts only, so the reach could not band a stored place. `least_turn`'s own doc says otherwise: its conditioning is "how far a point at `arm` moves per unit of rounding", and it "refuses where the turn's answer is not determined at ε by its inputs". That is a value, banded. So the README does not exclude the band on ρ.

*What the same text does give.* It splits one value into two doors: `least_turn` "for a turn a claim consumes", and `least_turn_selected` where none does. So the README turns the question into: does a claim consume the joint's place? The least turn's lever displaces geometry: a point at `arm` lands off by ε. The joint's slide displaces none in the profile. Measured, the loop agrees to 1.6e-15 between frames while the joint moves 12ε. That is why I still read it as a selection.

*The loft and skin pairing is the real case against, and I size it.* Sections pair segment by segment by index (`skin::check_shapes`; `loft.rs`, "Correspondence"). I modelled a ruled wall whose section joint slides by Δ. The wall moves normal to itself by about sin(φ)/4 of Δ, where φ is the angle between the paired segments' tangents: 0.025·Δ at φ = 0.1 rad, 0.35·Δ at a right-angle twist, and nothing at first order where the sections are parallel. So the other report's "first order" is right in general, and the coefficient is at most about a third. This is a model off the crate, not a crate measurement. It is the one place where the slide becomes a difference of points and not of labels.

*The body against a copy.* A moved copy carries the same bits (`[placement.frame]`: a placement "moves where the operand stands and none of its data"), so it has no slide against its original. Only a twin built independently at other sketch coordinates does. Then one body's fillet face overlaps the other's leg face in a strip Δ wide: nothing below ε, an escalation in the band, a sliver beyond it. That is a loud outcome in every case.

*One promise for every vertex* is the band's true merit and I do not answer it; it is the ruling.

*A fact against my state that fell.* I listed "the next fillet on the same leg inherits the slide". It does not. Every fillet side in `path.rs` is anchored at an authored on-path point (`resolve_arc_pending_ray_arrival` takes `arc.anchor`; `resolve_fillet` the ray's origin and the arrival's anchor; a seam, the entry point), and the run between two fillets ends at the anchor they share (`run_in_end`). No fit reads another fillet's stored joint. I withdraw that row. (likely: I read the doors in `path.rs`, not every caller.)

*The window against the band's width* stands unanswered. The slide passes ε = 1e-9 only when |ρ| < 1.4e-6·scale·R, which no buildable ρ reaches unless scale·R exceeds about 7e-3 m². The band refuses |ρ| < 1.97e-4·R at every size. *The band's price at small ε* also stands: 0.02·R at ε = 1e-11 and 0.2·R at 1e-12. At 1e-11 it refuses r = 4.9 in an arc of R = 5 whose joint, in that scene, is fixed to 0.007·ε.

**2. Final recommendation.** As stated at the top. The whole state is unchanged from round 3: centre by `Circles`; the fitted law, its tripwire and `FilletOffsetLeverTooShort` go; ρ classified once per circular leg, Zero or in band refuses; reach is the sign of P's side of the line through O and the corner; fit's margin is `min(R, |ρ|)·Δθ`; a Zero fit lands on the authored anchor on both sides; refusal payloads report the margin decided.

**3. The decision as I would put it to you.**

Where the sentence goes: `[placement.frame]`, after "the body up to that rigid map". The only claim at stake is the body's sameness between frames. `[intrinsic.epsilon]` is pointwise and both states meet it in the profile.

- *Selection:* "A vertex where two of the body's curves meet tangentially is a selection along them: it lies on both, and its place is the same in any frame only to the stretch over which they agree within ε."
- *Claimed:* "A cell's place is part of the body: every vertex, a tangent joint included, is the same in any frame to within the band." With it, "Float rounding" lists the fillet beside the least turn.

| | Selection (recommended) | Claimed |
|---|---|---|
| Rule | Fit and reach read the centre. Only ρ within its own band refuses. | Refuse when `R·box > reach·|ρ|` on an arc leg. Fit and reach read the stored joint as today. |
| Makes true | Every fillet with ρ decided nonzero builds. No verdict of the fillet's door changes with a rounding or a frame. The loop is the same to ulps in any frame. | Every vertex is the same in any frame to the headroom (K−1)·ε: 9·ε in a box-sized scene, about 0.02·ε in a unit one. Lofts and twins inherit that. No new kind of promise. |
| Newly refuses | A Zero ρ on any leg. Nested fillets (|ρ| < R) whose run past the joint is under K·ε·R/|ρ| (ten times today's at r = 0.9·R); under ε·R/|ρ| they land on the anchor. | |R − r| below 1.97e-4·R at ε = 1e-9 and 0.2·R at 1e-12, at every part size, on both legs and on line × arc. The loops refused are right to ulps. |
| Differs between frames | The joint, by Δ: 1.2e-8 m (12·ε) measured at ρ = 1e-7 in a unit scene; about 1e-7·scale·R at the edge of ρ's band. A loft wall through it, by up to about 0.35·Δ. An independently built twin can escalate against it. | Nothing beyond the headroom. |
| Reversible | Yes: the band can be added. | Yes: delete the band and re-pose fit. |

Both improve on today, where the outgoing joint differs by 27·ε between frames at ρ = 1e-4 and the incoming leg is unchecked.

**Facts the three reports still state differently.**
- *A following fillet on the same leg.* One report's table still lists the next verb's `leg.len` as a reader of the joint, as mine did. Read on `origin/main`, it is not one (above).
- *How a loft's wall moves.* "First order in the slide" against my "a fraction where the sections twist". They are one fact: first order, coefficient about sin(φ)/4, zero for parallel sections. Modelled, not measured on the crate.
- *The slide's constant.* One report writes about 3·u·scale·R/|ρ| beside the measured 12·ε at ρ = 1e-7; the measurement is 1.4e-15·scale·R/|ρ|, which is 12 to 34 unit roundoffs between two frames.
- *"A body against its moved copy."* It is a twin built separately; a moved copy has no slide.
- *What the claimed state promises.* The headroom, not ε; two reports say so and one says "within ε".
- *One estimate nobody measured.* The stored arc's flatness read may differ between frames for |ρ| within a decade of its band at ε = 1e-12. It matters only under the selection state.

**What would change my recommendation.** If you hold that where a cell ends is part of what a body claims, the claimed state follows and its price belongs to the reach, as with the least turn.

## For the orchestrator

**Nothing was built or run on the crate this round.** I read `origin/main` at 2c357c9f088a: `crates/profile/src/path.rs` (`resolve_arc_pending_ray_arrival`, `resolve_fillet`, `resolve_taken`, `run_in_end`, and every `FilletSide { anchor: .. }` outside tests), `crates/geom-core/src/linalg/rigid_motion.rs` (`least_turn`, `least_turn_selected`), `crates/sweep/src/skin.rs`. All crate measurements quoted are round 2's, on 4b3825279ae9.

**The loft number is a model.** A Python script builds a ruled wall between a fillet-arc segment and a partner paired by parameter, slides the section's start by 1e-6 along its circle, and reads the largest displacement normal to the wall. Results as a fraction of the slide: 0.0025, 0.025, 0.12, 0.24, 0.35 at twists of 0.01, 0.1, 0.5, 1.0 and π/2 rad; 0.04 to 0.07 for an untwisted partner of another sweep; second order (1.3e-6 at a slide of 1e-6) for parallel sections. It uses angle-uniform parameters, not the crate's rational arcs, and two sections only. If Ev wants it on the crate, it is one loft of a nested-fillet section against a twisted partner in two frames at ρ = 1e-7, ε = 1e-9.

**Scratch on disk, safe to delete:** `/root/.local/share/cad-work/designer-7400390b-fillet-lever-k3v9/` now also holds `r4/` (copies of five `origin/main` files for reading, and `loft_model.py`), beside the round-1 scripts and `probe-round2.patch`. No worktree or target directory exists; `/home/user/cad` is untouched; nothing is in the shared scratchpad.

**Corrections to my own earlier reports.**
- Round 2 and 3 tables: the row "the next verb on the same leg reads the stored joint" is wrong and should not be carried into any PR text.
- Round 3 premise check: "the rule's words do not cover a stored place" is wrong; `least_turn` bands a value. The PR body should frame the question as selection against claim, which is the README's own split.

**Not established, unchanged.**
- The re-posed fit is not prototyped in Rust by any report.
- The flatness-read estimate and the `Interval` lane's wider joint enclosure are unmeasured.
- No run at an ε other than 1e-9 or far from the origin.
- I did not trace the arc-arrival doors' anchors beyond the constructions in `path.rs`.
- The `[placement.frame]` sentence's provenance: one report names commit `de87a9fd39` ("FORK-S3P final"); nobody has confirmed Ev's own words on its PR.

**To file whatever the ruling.** The second lever (offset circles crossing near tangency, centre error about u·ρ·ρ/half-chord) with `work/profile/a-line-arc-near-tangent-crossing-resolves-coarser-than-eps.md`; and `work/profile/offset-circles-centres-are-placed-by-differences-of-squares.md` is reproduced by round 2's outgoing-leg rows.
