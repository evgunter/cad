# Designer A: what a projection establishes (PR 9446, D1 and D2)

## Recommendation (one rule answers both; confidence: likely)

**A foot is established by a length read against the consumer's ε: the Newton step from the
returned iterate, metered into metres along the curve or surface (after the domain clamp), is
within ε. How the run ended establishes nothing about the point.** A repeat, the budget and a
degenerate step are stops: they say why the run went no further, and the refusal names them, as
ratified. The run's target is "step within ε". A run that reaches it returns a foot; one that
does not stops short and is read by the value it stopped at ((iv)), as on the head.

- **D1.** An exact repeat establishes that further steps give no new iterate, and nothing about
  the point. A cycle one float wide and the reviewer's 2-cycle over all of [0, 1] are the same
  event. What tells them apart is the step at the returned iterate (1e-16 m against 1 m), which
  is a value, and (iv) already says a run is read by its value.
- **D2.** The consumer does nothing special: 100–1000 m out, the run reaches the target in 3–5
  steps and returns a foot. Finding 2 exists only because the head's one settle test is the
  cosine at 1e-12, which is ill-conditioned: its residual `S − P` cancels, so the least cosine a
  run can compute is about (coordinate spacing)/(offset). `[simple.conditioned]` says to re-pose
  such a formula. The step's length is the same condition re-posed: `|r|·cos/(1 − κ|r|)`, a
  length that loses no digits as the offset shrinks.

Why ε: "how far is this iterate from the stationary point, along the curve" is a length in
model space, and `[verdicts]` reads every length at the band. Admission keeps ε no smaller than a
coordinate's spacing at the box edge, so the target is reachable across the session box. Base's
1e-13 m step exit was this rule with a constant where ε belongs, hence its failure past 512 m.

## Measured (my probes on the wip branch's trace; files beside this report)

A run settles at its first iterate whose metered step is ≤ ε, ε ∈ {1e-6, 1e-9, 1e-12, 2e-13}.
- **Finding 2's bump runs** (361 points; offsets 1e-12 … 1e-2; shifts 0, 100, 400, 1000 m):
  361 of 361 settle at every shift, offset and ε, in a mean of 3.0–4.1 steps (5.2–5.5 at ε 2e-13
  and 1000 m, worst 27 of 32). At 1000 m the foot is within 1e-12 m of the true foot.
- **Curve battery** (the lane's four curves, points and seeds), ε 1e-9:
  - clamp-closed cycles: 0 of 6,183 off-curve and 0 of 8,998 on-curve settle; wide interior
    cycles: 0 of 18, and 9 of 34 (each a local minimum on its point); cycles ≤16 floats wide:
    878 of 878 settle, each a local minimum;
  - every interior settle is stationary (cos < 1e-5) at every ε: no false foot;
  - at ε 2e-13, 3,280 of 46,408 cosine exits still have a step above ε when the cosine fires:
    the 1e-12 cosine leaves a foot up to `|r|·1e-12` off. It is neither needed nor enough.
- Not run: the suite. The seven rows that go red with cycles stopped short have cycles 1–7
  floats wide (about 1e-15 m), which settle; the carried-rim row's 91 wider ones are unresolved.

## Premise check (designer.md §1)

1. **D1 and D2 are one question, and it is not about repeats.** The PR answers "where does the
   run stop" and lets that stand for "what did it establish". The ratified sentence governs
   only the first. What the issue is evidence of: nothing represents the foot claim. `Ok` means
   "the run ended in one of three ways", and each consumer supplies its own belief about that.
2. **The answer lives in what a projection returns**, not in 20 consumers or a rule about
   cycles. Three things are read off a projection, and only the first holds at every exit:
   - *a point of the curve and its distance*, an upper bound: enough for "is P on S";
   - *a foot*, that point being within ε along the curve of a stationary point of the distance:
     needed by every reader of the parameter or of a stand-off (`spline_end_param`,
     `ring_path::spline_wall::foot`, `ssi::handle::foot`, `end_state`, the chart feet, limb 1);
   - *the nearest point*: never established (a far branch), as the honesty section says.
3. **A correction to the brief.** The band reading of a stopped run cannot serve finding 2: it
   accepts only a Zero distance, and those points stand off by more than ε. They need the
   second claim, which the head cannot make at those poses.

## The final state

- The projector takes the consumer's ε (through its `Band`). The loop stops at: target (metered
  step ≤ ε), repeat, budget, degenerate. `ProjectionStop` gains `Repeat`. The cosine test and
  `PROJECT_EPS_COSINE` go (the Dual-tangent note is restated on the step).
- `Ok` carries the foot with **both residuals at the consumer's scalar**: the distance (across
  the curve) and the metered step (along it), so a certifying consumer bands the second as it
  bands the first. The refusal carries the stop and the best iterate, read as today.
- A parameter read off a projection is then within ε of a stationary point along the curve, so
  consumers that read `t` or `(u, v)` unbanded (MAJOR 1's list) need no check of their own.
- Left possible: a foot that is stationary but not nearest (unchanged, documented). "Step
  within ε" is first-order, sound where the Newton denominator is well off zero (next section).
  Reversible: the stop set and the target are local to the two loops.

Worked example: `branch_at`, the strip 300 m out, seed 1 µm above it, ε 1e-9. Base settles on
its 1e-13 m step. On the head the cosine floors near 1e-8 and no iterate repeats: Budget, the
best iterate reads 9.955e-7 m, past the band, `FootPointInconclusive`. Proposed: by the fourth
step the step is under 1e-13 m (from the bump runs at 100 and 400 m; this row itself not run),
within ε; a foot comes back at distance 9.955e-7 m and the branch is seeded.

## A second gap the same rule should close (likely; separable)

"Stationary" is weaker than a closest-point search means. Measured on the head (the exits are
base's too, by reading):
- 5,754 of 46,408 off-curve cosine settles are stationary but not local minima: Newton
  converged on a local maximum of the distance;
- 7,037 off-curve and 9,178 on-curve zero-step exits return `Ok` at a domain end from which the
  distance falls inward. The Newton denominator `|C′|² + C″·r` is negative there, the step
  points outward, the clamp pins it, and the zero step reads as "a domain-end foot". Example:
  the cubic, P = (−3.9588, 2.8553), seed 2: `Ok` at t = 2, distance 6.41 m.

The denominator is what Newton divides by, so under "Re-posing, never charging" its sign is a
pose read first: positive (a minimum), negative (a maximum), near zero (the focal pose, P at a
centre of curvature, where no foot is well-conditioned). I recommend the foot claim be "a local
minimum": step within ε **and** the denominator positive (the Jacobian positive definite on a
surface); at an end, the distance not falling inward, read from the sign of `C′·r`. A run that
fails it stops short under a named stop. It decides what "foot" means, so it is one decision.

## Alternatives, and why each lost

- **A′. The projector stays tolerance-free, reports the metered step, and each consumer bands
  it.** Same claim and soundness, and the result's bits do not depend on ε. Lost because the run
  then has no target: it runs to a repeat or the budget, and far runs never repeat, so every
  projection past about 100 m pays 32 steps; and the cosine must stay as a private early exit
  that is wrong at tight ε, or go. Close; defensible if Ev wants `geom` to hold no ε.
- **B. A repeat settles only where the cycle is narrow.** At adjacent floats it refuses the 2–16
  float cycles (723 on the battery, 6,858 in the suite, the seven rows). At N floats, N is a
  count of spacings standing for an error, which the ratified bullet forbids. It answers D1
  only: finding 2's runs never repeat.
- **C. Every cycle stops short, read at the band** (the reviewer's second option). Sound. It
  leaves D2 open and widens it: no point standing off a far surface by more than ε gets a foot,
  which refuses naturally written geometry (Ev's PR 8299 condition).
- **D. Keep the head; each consumer checks stationarity.** One claim kept in step by hand in 20
  places; D2 unanswered. **F. Scale the cosine threshold by spacing over offset.** A rounding
  estimate held at a site; `[simple.conditioned]` forbids it.
- **E. Restore base's 1e-13 m step exit.** An absolute length, neither a tolerance nor
  scale-free; refuses past 512 m. The recommendation is E with ε in the constant's place.
- **G. A proved foot** (interval Newton, a Kantorovich test). The only answer that makes a miss
  definite in (iv)'s sense; the policy module excludes it on purpose. Not this PR.

## Ratified text (designer.md §2)

- "Where an iteration stops" and (iv)'s sentence were written by the ONEROUND lane (commit
  `1d3228383`) and approved by Ev on PR 9022 ("sounds good"): approved agent text, not Ev's
  wording. I would not change what either decides.
- I propose one clarifying sentence for the bullet, since the PR read "stops on its own progress"
  as licence to settle on the stop: *the stop says why the run ended; what the run established
  is read from the value it stopped at.*

**Confidence.** **Sure**: one rule answers D1 and D2, and it belongs in what the projector returns. **Likely**:
the claim is the metered step read at ε (two batteries, no suite run); the projector takes ε,
over A′ (easy to reverse); the local-minimum condition (**sure** on the head's counts).

## For the orchestrator

- **Not checked.** (1) The suite under the rule, at the four ε. (2) ε 2e-13 at the box edge: all
  361 settle, but the least step a run reaches there is 1.3–1.7e-13 m, 0.65–0.85 of ε. A steeper
  chart, where one float of parameter is more metres, may not make it; measure before the PR
  claims it. (3) Surface cycles: my surface runs were the bump only.
- **Defects off the question** (not filed; ONEROUND's or the projector owner's):
  - the domain-end and local-maximum settles, if not taken into this decision;
  - limb 1 reads a settled foot's distance past the band as a definite miss (`rest_rows`'
    `PastTheBand`), but a settled foot bounds the distance only from above, so by (iv) that arm
    is undecided unless the seed sweep is shown to find the nearest branch;
  - `pcurve_cache::spline_incidence::Net::foot`, a third projector, stops on `1e-12 ×` the domain
    width where the same metered step belongs (reviewer's S4);
  - ONECOPY's `a-parameter-difference-is-decided-through-the-metres-margin-door` is the same idea
    (a parameter difference made a length by the carrier's speed); the two should share a door.
- **Probes**: `probe_zz_loop_probe.rs` (tests `zz_a_curves`, `zz_a_bump`) and
  `probe_zz_a_probe.rs`, beside this report. Nothing was pushed; I read no `analysis/` branch.
