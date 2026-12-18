Designer B, round 3.

## Recommendation, with movement
I move to the other designer on points 1, 3 and 4. I confirm point 2 on curves with a new measurement. One wording difference remains on point 5. Confidence: likely overall; local forming is sure on curves and on the bump.

**1. The claim's quantity: the along-curve residual |C′·r|/|C′|, read at the band. I move from the metered step, and I drop my focal-pose stop; that case is admitted.**
- Why I moved: the step g/g′ divides by the Newton denominator, which vanishes at the focal pose. The residual divides only by the speed, which does not vanish on a regular chart.
- Measured, on the arc centre: a rational-quadratic quarter circle of radius 2, its centre projected (the fillet-centre case).
  - The head settles at once by the cosine (0 iterations, distance 2.0) at the origin. At 300 m out it settles at t = 1.4286 with distance 1.99999999999996. Every point of the arc is a foot there.
  - The step is noise over noise, so a step rule cannot settle; the residual is at rounding and settles.
- The residual claim stays true at the focal pose, and nothing there claims a place. That is 9181's "which, not how near", and the geometry's own condition. So no named stop is needed.
- Does it serve MAJOR 1's parameter readers? Yes (likely), for what they need. A `Foot` guarantees that r is normal to within ε at C(t), so a macro cycle (cos 0.08–0.4 at metres of distance) cannot be one.
  - Away from the focal pose its place along the curve is within ε/(1 − κ|r|).
  - Near the focal pose no criterion places it, and a reader that needs the place reads C(t) against its own feature at the band, as `STEP_VERTEX_BUILT` and `on_description` already do.
  - The distance at C(t) exceeds the least distance by about r_tan²/(2(1 − κ|r|)): at ε 1e-9 and 1 − κ|r| = 1e-6, that is 5e-13.

**2. Forming the residual locally: owed, sure. It belongs to this PR. It answers D2.**
- Measured on curves (new): the head's own curve projector, unchanged, on four curves (cubic, quartic, rational, arc). 400 points × 4 normal offsets (1e-12, 1e-9, 1e-6, 1e-3), so 1,600 runs per curve per shift, at shifts 0, 300 and 1000 m along (1, −0.7, 0.3).

  | shift | built `Ok` | locally formed `Ok` (P subtracted from the control net, origin projected) |
  |---|---|---|
  | 300 m | 379–585 | 1,580–1,591 |
  | 1000 m | 146–279 | 1,580–1,591 |

  - The locally formed runs' 9–20 refusals per curve are the same count as at shift 0.
  - The residual at the returned t, re-read about the unshifted curve, is ≤ 2.7e-14 m locally. As built it reaches 1.9e-13 m.
  - The local residual's floor (about 1e-14 on the polynomial curves) is the stored control net's own rounding at that pose, which no projector removes.
- So finding 2 is a forming defect. It is a regression this PR exposes by deleting the 1e-13 exit, so it lands here, before or with the criterion, not as a later row.
- With it, D2 needs no consumer rule and no settle rule of its own.

**3. Interior maxima: a separate row that predates the PR. I move.**
- My d < ρ pose was there to make the step sound. The residual needs no such pose for soundness.
- "A foot is a local minimum" is about what the word means (a closest point), and base's cosine already settled at maxima.
- File it as a row; it does not ride this decision.

**4. The best iterate: least along-curve residual (moved from shortest step). Least distance is acceptable as a second choice.**
- It is the value the door reads.
- Since |r_tan| ≤ |r|, a Zero distance implies a Zero residual, so `read_stopped`'s Zero-distance path folds into the one door. An on-surface reader then reads the foot's distance at its band.
- Shortest step is a place reading and is noise at the focal pose.
- The ends fix is agreed: the one-sided sign, and the active-set step at a surface edge.

**5. One sentence. The text I would sign:**
*"An end of progress (a repeat of an iterate, the budget, a degenerate step) is a stop: it says why the iteration ended and establishes nothing about the value it ended at. What the iteration established is read from that value by its reader, at the band where the value is a length."*

- Difference from theirs: "against its target" would leave a target inside the iteration. Under the agreed A′ the projector holds no ε and has no target; the reader decides. I'd also sign theirs with "against its target" replaced by "by its reader, at the band where it is a length".
- Naming the degenerate step is optional to me.

## What is not checked
- Local forming on rational surfaces and the suite, and `branch_at` at 300 m.
- The residual criterion over the suite at the four ε.
- The surface active-set step (not built).

Probe: `crates/geom/examples/zz_local.rs` on my wip worktree.
