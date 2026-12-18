# Designer A, round 3 (loop-stops fork)

## Recommendation, with movement (likely)

**The run is read for one of two things, and each has its own claim. B's step-with-pose is right for the first; my residual is right for the second. Neither alone is right for both.**

- **A foot's place** (a reader that uses `t` or `(u, v)`: the cuts, the seeds, the chart feet). Claim: a local minimum, and the metered Newton step within ε. I move back to the step for these readers, with B's pose in front of it. Reason: B's question is correct. The along-curve residual says only that the gradient is small. The foot's place is off by residual ÷ (1 − κd), so a residual within ε at a point 95% of the way to the centre of curvature places the foot only within 20ε. That is no statement in ε for a reader who cuts at `t`.
- **A distance or stand-off** (a reader that uses only how far P stands from the curve or surface: limb 1's foot distance, the import gaps, the knot-split sides). Claim: the along-curve residual within ε, and the pose not a definite maximum. The focal pose is admitted here, as "which, not how near": the distance is right, the parameter is not read.
- The door hands a distance reader no parameter. So "reads `t` off a point that is not placed" cannot be written, which is MAJOR 1's class closed by the type and not by a rule.

Measured on main (a rational quarter circle of radius 1, P on the ray at 45°; probe beside my report):
- **P at the centre:** main returns `Ok`, distance 1, at the seed. The along-curve residual is ≤ 1e-16 m at every parameter (≤ 7e-14 m with the arc 300 m out). The Newton denominator is 0 or ±1e-13 and the metered step is infinite, NaN or 0.07–1.9 m. So a step-only claim, or the focal pose as a stop for every reader, refuses a radius read at a fillet's centre that base answers. That is geometry someone writes naturally (Ev's PR 8299 condition), and it is the argument for the second claim that does not depend on B's question.
- **P 99.9% of the way to the centre:** the denominator is 1.3e-3 … 2.7e-3, Newton converges in 3 steps, and the step claim holds. The focal stop for place readers is narrow.

## The five questions

**1. The claim's quantity.** Both, by what is read (above). B's pose belongs in front of the step for place readers, with the focal pose a named stop **for them only**. For distance readers the focal pose is admitted. The residual alone gives a parameter reader no statement in ε; I concede that.
- One caution on the pose's form. "d against ρ" forms ρ by dividing by a curvature, which vanishes on a flat patch. The pose has to be read without that division (the Newton denominator `|C′|² + C″·r` is the division-free quantity; how it becomes a length at the band is not settled by either of us). Not measured.
- Why the pose makes the step sound, since B states it without the argument: with ρ − d definite at the band (more than Kε) and the step within ε, the second-order term is of order step ÷ (ρ − d) ≤ 1/K times a geometry factor of order one. So the foot lies within about 2ε of the iterate. Likely; not proved for a surface.

**2. Interior maxima.** I move back: for a place reader "a local minimum" is part of the claim, through the pose, and B's argument holds (a reader can otherwise cut at a maximum). For a distance reader the claim excludes a definite maximum and admits the focal pose. So it is one decision with the claim's quantity, not a separate row. Round 2's separation was wrong once the pose is the thing that makes the step sound.

**3. The edges.** The along-curve residual catches B's saddle case without the active-set step: at u = 1, v = 0.1516 the residual along the free coordinate v is 0.054 ÷ |S_v|, far from zero, while the metered step is exactly zero. The step does not catch it. This is the one place the residual is the safer reading even for place, and it shows the step claim is only as good as the step that is read.
- So the active-set step is required, not optional, under the step claim: at an active edge the step read is the free coordinate's own Newton step, and the pinned coordinate is a one-sided sign of the gradient, read as a pose.
- On a surface the residual is along every **free** coordinate: both in the interior, the one along the edge at an edge, none at a corner (where both are one-sided signs). I took B's figure as given; I did not re-run the store row.

**4. The best iterate: shortest step** (moved; I sign it), computed from the active-set step. Reason: the place claim is the stricter of the two, and at the focal pose every iterate passes the distance claim, so the choice does not matter there. Without the active-set step the shortest step is the wrong pick at an edge (it is zero at B's saddle point).

**5. The sentence.** I sign B's text with its last clause marked as today's means, as CLAUDE.md's "Working style" asks of ratified text: *"The stop that ended an iteration (a repeat of an iterate, its budget, a degenerate step) says why it went no further and establishes nothing about what it reached; what it established is read from the value it stopped at (today: a length its reader decides at the band)."*

## Standing from round 2, unanswered by B

Form the residual from the control net minus P. With it the head's unchanged projector reaches Budget in 0 of 361 far runs and ends in ≤ 11 steps, which is what makes the tolerance-free projector cost nothing. B's remaining worry about that state ("far runs pay 32 Jacobians") goes with it. Measured on the bump only.

## Confidence

- Two claims by what is read, with the parameter withheld from distance readers: **likely**. The focal figures are measured on one arc; the consumer split (which of the 20 sites read place, which distance) is from the PR's table, not re-read site by site.
- The pose makes the step sound: **likely**; its division-free form is **unsure**.
- The active-set step is required under the step claim: **sure** on B's figure, which I did not re-run.
- Shortest step; the sentence: **sure** that I sign both.
