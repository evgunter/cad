Designer B, round 2.

## Recommendation, with movement
**I move from the cell test to A's criterion (the metered Newton step, read at ε). I move on the cosine (drop it) and on the best iterate (shortest step). I hold that the edge defects need the active-set step and a one-sided sign, under either criterion. On where ε is read, I lean to A′ in one geom-brep door rather than ε inside `geom`, but A is acceptable.** Confidence: likely.

Why I moved. The cell test asks the f64 lane to account for its own rounding, and DESIGN `[simple.conditioned]` keeps that out of the f64 lane. The fork log and the scalar log show that 9181's three designers all agreed "no `Interval` inside an `f64` run" (round 5), and the scalar log notes that 9203's foot "rests on the same standard". So my cell test runs against an agreed position on the very class this is. The cell test also fails A's test of usefulness (below). The argument stands without reference to the question.

## 1. The settle criterion
- **`Ok` should claim "a local minimum, within ε along the curve or surface to first order".** "The arithmetic cannot exclude stationarity within one float" is not that claim.
- **Does the cell test serve the parameter readers? No, not without their own check (sure).**
  - It places the foot within the evaluation's rounding divided by (1 − κd), and that quantity states nothing in ε. My own figure shows this: at 1000 m the cell-settled (u, v) lay within 7e-13 of the planted foot, so it holds no statement at ε 2e-13 either.
  - Near the focal pose (the point near a centre of curvature) the residual f is flat. The cell test then passes over a wide range of parameters, so its foot is unbounded in metres.
  - A reader that cuts at `t` (`spline_end_param`) would still need its own check.
- **Is "step within ε" sound near the focal pose? Not as stated (likely).**
  - The step g/g′ estimates the distance to the root only to first order. As g′ (= |C′|²(1 − κ_n d)) goes to 0, the second-order term dominates, and the root can lie far beyond the step.
  - The fix is a pose decided before dividing ("Re-posing, never charging"). The focal pose is a length comparison, the distance d against the radius of curvature ρ along the residual, read at the band:
    - a definite d < ρ side (g′ > 0) is a minimum, and there the step claim holds;
    - within the band it is the focal pose, a named stop, undecided;
    - a definite d > ρ is a maximum, not a foot.
  - This makes A's denominator sign well-posed instead of a raw f64 sign near zero. I did not measure it.
- **Does PR 8299 / 9181 bear? Yes, against my cell test, as above.**
  - 9181 withdrew `Interval` inside an f64 run as a decision of its own, deferred to 9001. It did not rule it in. 9181's approved principle is also that an f64 search "proves which root a number stands for, not how near it lies", and that nearness is asked by the reader at the band.
  - That reads directly onto the projector. The run claims which stationary point (a local minimum, in its basin). Nearness is the step, a length read at the band. A's criterion fits that; mine does not.

## 2. Does the projector take ε?
- **A (ε inside `geom`) loses three things:**
  - `geom`'s policy module says the projector "decides nothing". A makes it a band-decision site. That decision's name and recourse belong to each of the 20 callers' rows (`read_stopped` already takes the caller's `row`), so A needs either the caller's row passed into `geom` or an unnamed decision.
  - Its results' bits depend on the band.
  - step-import's file band (ε_in) and the run band would each re-run the search.
- **A′ (tolerance-free; the run reports the step and distance at its best iterate; one geom-brep door, `read_stopped` generalised, decides "foot" at the caller's band under the caller's row) loses the target.**
  - Its runs end only on a repeat, a zero step or the budget, and far runs never repeat, so every far projection pays 32 Jacobians.
  - That is a cost, not a semantic defect. A says the same. I flag it only as a feasibility question for SSI's hot paths, which I have not measured.
  - What A′ gains: one uniform path. Every run ends on a stop and is read by its value ((iv)), and the decision has one owner.
  - If the cost matters: the door can hand `geom` a plain length to stop at (band.zero()). That is a raw iteration stop with no decision in `geom`, while the door still decides. The one drawback is a second, raw reading of the same length.
- **B's tolerance-free cell test loses** the ε statement the parameter readers need, and it puts an `Interval` read in the f64 run (§1).

## 3. The cosine
**Drop it (moved from "keep, unsure").**
- The cosine divides by the vanishing distance, which was my own argument in round 1.
- A measured 3,280 cosine exits with step > ε at 2e-13: not enough.
- Under A′ it is worse than redundant, because an early cosine exit hands the door an iterate that fails ε where more steps would have passed.
- Its 1,977 non-minimum settles on my curve battery (maxima) go once the local-minimum pose is required.

## 4. The domain-end and local-minimum defects
**Part of the claim, and therefore one decision with the settle criterion. But the step machinery is a separate fix, and it is the same fix in both states (sure).**
- The decisive fact, from my store-row trace: on the saddle with the point (1.2, 0.5, 0.5), the head converges to u = 1, v = 0.15162306305090162 with an **exactly zero metered step**, while f_v ∈ [−0.05379, −0.05379].
  - The clamped coupled 2×2 step's v component balances the clamped u.
  - So A's "step ≤ ε" settles a point that is not stationary along the edge, exactly as the zero step does.
  - A's curve-end sign test (C′·r) does not cover a surface edge.
- **Both states need two things:**
  - at an active edge, the free coordinate's 1-D Newton step, with its metered step being the one read;
  - at an end, the one-sided sign of the gradient (the distance does not fall inward), read as a pose.
- Without the first, `store_rows::a_candidate_off_the_chart_refuses_unmoved` stays wrong under either criterion. It went red under the cell test, and under A it would pass on a false foot.

## 5. The best iterate
**Shortest step (moved).**
- The best iterate should be the one that minimises the value its reader reads. Under A or A′ that value is the step.
- Zero readers (on-surface points) differ from it only to second order near a foot. Away from a foot, neither choice lands within the band.
- Head's choice is right for this criterion. Under the cell test it was not.

## 6. A sentence I would sign
*The stop that ended an iteration (a repeat of an iterate, its budget, a degenerate step) says why it went no further and establishes nothing about what it reached; what it established is read from the value it stopped at, a length its reader decides at the band.*

This is A's sentence with the stops named and the band added. It changes no decision. It closes the reading that let head settle on a repeat. It goes to Ev (PR 9022's text).

## Re-runs
None. The decisive facts were already measured: the edge trace (zero step with f_v = −0.054) and the 7e-13 cell-settle offset at 1000 m. The focal-pose decision and A′'s iteration cost are unmeasured, so neither is a claim.
