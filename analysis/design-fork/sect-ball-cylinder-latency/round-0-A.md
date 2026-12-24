# What a boolean on curved faces should compute before it answers (designer A)

## Recommendation

**Store the curve where a ball meets a cylinder as the closed form it is, and not as a spline fitted to it. Every proof the boolean owes today stays owed.** The operation is slow because each reader of a section edge pays per span of the spline, and at the default ε each loop is a spline of about 1,000 spans. The proofs are not too many; they are about the wrong object.

Three decisions, in this order:

1. **A section with a closed form is stored in it.** Extend this from conics and one torus case to every pair where the section can be solved for by one square root (the rule is below). It covers ball × cylinder, and most everyday pairs of analytic surfaces.
2. **Where no closed form exists, the fitted curve has as few pieces as ε allows.** Today the march spaces its samples about twice as finely as its own certificate needs.
3. **The target:** a boolean whose sections all have closed forms takes about 0.1 s, whatever ε is. One that needs a fitted curve takes at most about 0.5 s at the default ε.

Nothing is answered before it is proved, and no parallelism is needed. Confidence: *sure* of the cause and of 1's direction; *likely* that 1 alone brings ball × cylinder to about 0.1 s; *likely* for 2; the figures in 3 are a judgement.

## The premise, corrected

The brief asks which certificates are owed, at what precision, and which can run at once. That takes the thing certified as given. The measurements say it should not be. All were taken for this report: `--release`, one thread, shared machine, seconds from 2–3 runs.

| operation | section curve | seconds | 10⁹ instructions, whole process |
|---|---|---|---|
| ball ∪ rod, axis through the centre | circles | 0.015 | 0.16 |
| ball ∪ rod, axis 0.1 off (the brief's) | two fitted loops | 2.1–2.4 | 27.3 |
| torus (R 2, r 0.5) ∪ block, face parallel to the axis | `Spiric`, a closed form | 0.05–0.07 | 0.45 |
| the same, face tilted by 0.05 | fitted | 5.1–5.3 | not counted |

- **The third and fourth rows are the controlled comparison.** The operands are the same, and both sections are quartics that no rational curve can represent. One is stored in closed form, and it is about 90 times cheaper, with the same gate, the same tier 3 and the same volume proof.
- **The cost follows the span count.** A cubic fit's spans grow as ε^(−1/4), a factor 1.78 per decade. Ball ∪ rod takes 0.50, 0.73, 1.39, 2.63, 4.18 and 6.55 s at ε = 1e-6 … 1e-11. The closed-form torus row stays at 0.05–0.08 s from 1e-6 to 1e-11.
- **The count is what the march's formula gives.** `h = (24·0.02·ε/κ³)^¼` predicts about 1,000 steps round a loop of radius 0.3. The profile shows 3,976 calls of `one_arc::face_roots`, and `work/sect/a-spline-built-again-cuts-its-speeds-again.md` counts 1,994 `Interval` span cuts for the two loops.
- **So the profile's stages are one cost seen from several readers**: the tube, the narrow tube, the side reading, the contact, the feet, the projected images. "Mostly the first computation of each thing" is right, but making any one of them cheaper leaves the rest.

**The kernel already has the closed form and discards it.** `pair_section/ruling.rs` reads this section in closed form, two meetings on each ruling, to count its components and seed the march. `march_over_the_ball` then marches the same curve, fits a spline, proves the spline, and matches it one to one against the count. That is one thing represented twice and reconciled, which [one-way] is against.

## Decision 1: the closed form

**The rule.** A cylinder or cone is made of lines (rulings); a surface of revolution is made of circles (parallels). *Where each such line or circle of one surface meets the other in at most two points, given by a quadratic, the section is the graph of that quadratic's root*, so it has a closed form with one square root. This holds:

- **along the rulings** of a cylinder or cone, against any quadric: plane, sphere, spheroid, cylinder, cone;
- **along the parallels** of a torus, sphere or spheroid, against any plane, any sphere, and any surface of revolution on a parallel axis. The square of the distance to the other axis is linear in cos u and sin u, so the partner cuts each parallel at mirror-image points.

It fails, and the fit stays, for a torus against a tilted cylinder, cone or torus, two spheroids on skew axes, and a spline with anything.

**The curve.** For a cylinder of radius r and a ball of radius R whose centre is d off the axis: `z² = A + B cos φ`, with `A = R² − d² − r²` and `B = 2dr`.

- *The rod passes right through* (A > B): two loops, `z = ±√(A + B cos φ)`, parameter φ.
- *The rod breaks the ball's silhouette* (|A| < B): one loop. φ folds at two rulings, so the parameter is ψ, with `sin(φ/2) = κ sin ψ`, `z = √(A+B)·cos ψ`, `κ² = (A+B)/2B`. No square root vanishes, so the speed does not degenerate.

I checked both numerically: the residual on the ball is at most 4e-16, and the speed stays between 0.30 and 1.24, including at κ = 1 ± 0.001, beside the pose where the loops join. The same substitution works between any two simple zeros of the discriminant. I checked it for two crossing cylinders of unequal radius (residual 2e-16).

**What it makes true**

- **The curve is on both surfaces by construction**, proved by comparing coefficients and valid for all parameters at once. Nothing is sampled between.
- **Which branch it is, is a sign and an arc**, not a search. [edges] already says so: where the curve is "a closed form of the surfaces' contact or crossing", the selector is *structural*, and "what is true by construction is not measured". The witness and its two tubes go for these pairs.
- **A point's foot is read off** (its angle and its sheet), replacing 14,255 iterative searches.
- **Nothing depends on ε**: not the cost, and not the stored edge.
- **A dual number carries the curve's derivative by ordinary arithmetic**, and an interval holds a family of such curves with no fit structure to agree on (C6).
- **C9 is kept.** Certification uses `±×÷√` on `(cos, sin)` as a point of the unit circle, never a library sine.

**Shape in the code.** One curve kind: a chart, the coefficients of the quadratic, the sheet, and the arc between its zeros if it has any. `Spiric` is the case "plane parallel to a torus's axis" and should be absorbed, so that there is one such kind and not one for each pair. It also gains the one-oval pose, which `Spiric` cannot state.

**What must land with it, or it is a regression**

- *A closed-form edge as an operand.* `curve_face` refuses a `Spiric` against anything but a plane (`Door::Spiric`; `work/reachhold/spiric-operand-edges-reopen-with-their-first-producer.md`). Fitted edges are not refused there. The new kind needs that door built: the partner's residual along the curve is one function of ψ, met by certified bisection.
- *Quadrature of a sphere, cylinder or cone face bounded by it.* The torus lane (`props/spiric.rs`) is the pattern.
- *STEP.* No exact entity exists, so export writes a spline fitted for the file, as Ev ruled for the spiric (PR 1858, Q4). Import must recover the closed form from the two surfaces, as [import] asks.
- *Near a node* (κ → 1) the pose decision still escalates in the band, as today.

*Reversible?* Yes: it is an enum arm, and the fit remains for other pairs.

## Decision 2: a fit no finer than its proof needs

`SSI_STEP_DEVIATION = 0.02` spaces samples so that the fit's error is far below ε. Raised to 1.0 in a throwaway build, **ball ∪ rod fell from 27.3 to 13.8 × 10⁹ instructions** (2.4 → 1.2 s) and the tilted torus from about 5.0 to 3.4 s, both still ending in a body through the unchanged certificates. Past 1.0 there is no gain, because the certificate refuses spans and has them halved.

- **The principle:** the certificate decides whether a fit is good enough, so the march should start coarse and refine where refused. C3 already says "more samples go only where the certificate asked for them", so this needs no ruling, only a lane.
- It was tried on two poses. The refusal rows and the ε matrix must run before it lands.
- **The larger lever is the degree.** A cubic's spans grow as ε^(−1/4), a degree-7 fit's as ε^(−1/8). By the same formula a loop would need some tens of spans, not a thousand, each dearer. Untested; *likely* worth several times. This is what the torus and spline pairs need to reach 0.5 s, so measure it before promising that figure.

## Decision 3: what "fast enough" means

The 0.5 s in the row is an example without an argument. `work/perf/plan.md` §1.1 has an envelope, marked assumed and not ratified: 50–150 ms for a preview while dragging, 1 s for a committed edit.

- **About 0.1 s for closed-form sections**: it fits the drag preview, and an edit that reruns ten such booleans stays near the commit budget. Flat faces take 0.02–0.03 s and the spiric 0.05–0.07 s today, so it is attained elsewhere in the kernel.
- **About 0.5 s for a fitted section**: half of one commit, so an edit can hold one or two.
- **The principle to ratify is the first half without a number:** *an operation's cost is set by the shapes and not by ε, wherever its answer has a closed form.* The figures are its current means. As `memories/perf-measurement-lane.md` has it, timings are reported and never gate.

## Ratified text that changes

- **`crates/geom-brep/README.md`, C1.** Its principle, "stored in the most exact form that the pair of kinds allows", stays and is what this follows. Rung 2 becomes the rule above, and the closed list of kinds gains this one in place of `Spiric`. *Provenance:* the ladder is agent-written and approved whole (PR 85). It sent quadric pairs to a fit because "generic quadric × quadric is degree 4+". That rules out a rational curve, not a square root, and the alternatives it lists do not mention one.
- **PR 1858** is Ev's own ruling: a special kind for the spiric because "the kernel already represents Ellipse as a special case", and a fit "for the cases where it's not something we already have a special case for". This proposal keeps the reason and moves the line: one kind for a whole class, where that PR weighed one configuration against a root-finding kind. Ev should be told it moves.
- **DESIGN [surfaces]**, the list of curve kinds. The section's own reason, that analytic surfaces "mostly meet in closed forms", becomes true of more pairs.
- Nothing in [topology], [verdicts], C2 or C9 changes.

## The alternatives, and why each loses

- **Answer first, prove later.** The boolean returns a provisional body and proofs run behind it. It hides the wait and does not remove it. Every later operation must accept unproved operands or wait, so there are two kinds of body and a refusal can arrive after work is built on it. [topology]'s one gate goes. A drag preview may already march uncertified ([edges]), and that is enough.
- **Fewer or looser certificates.** No one certificate dominates: the largest single walk is 23 %. To come from 27 to 4.6 × 10⁹ most of them would have to go, and at ε = 1e-6 the operation still takes 0.5 s.
- **Run them in parallel.** At best the core count, so about 0.6 s on four idle cores with perfect division. It takes the threads that independent nodes of a document use, and does nothing for a tight ε. Sound later for fitted pairs; not the design.
- **Keep the fit and only thin it (decision 2 alone).** Measured at a factor of two for the constant. With a higher degree it might meet 0.5 s, and it would serve every pair, so it is the real rival. It still leaves an exact curve stored as an approximation, a tube to prove, and a cost that grows with ε. Take it for the pairs with no closed form.
- **A kind for ball × cylinder alone.** Same speed for this row, but the next pair (two pipes, a cone and a ball) needs its own kind and its own arms.
- **Leave it, and take the rows left.** The tracker shows this stops near 2.3 s, and I agree.

## For the orchestrator

- **Scope.** 82 non-test files name `Curve3::Spiric`; the new kind answers at each. That is work, not a reason against. If staged, do cylinder × sphere first, with the operand door, quadrature and import in the same program.
- **If decision 1 is taken**, SSIARITH's two one-arc rows no longer bear on this operation. They still matter for fitted pairs.
- **A trap for re-measuring:** `CAD_TOLERANCE_EPS=1e-12` is now refused as below the floor and the run silently uses 1e-9 unless the program prints its ε. `bc_timer` does not. A 1e-12 figure taken with it today is a 1e-9 figure; I used 1e-11.
- **Not checked:** I built no prototype of the new kind. The 0.1 s rests on the spiric, which goes through the same pipeline on other faces. The rule for parallels is algebra that I did not run.
- **Independence:** a process listing I took to find my own build showed designer C's timer source, which times a coaxial rod and a torus cut by a brick. My torus comparison was already written; I added the coaxial row after seeing it. I saw none of C's results or reasoning.
- **Throwaway code** in my checkout, uncommitted: `crates/sweep/src/bin/bc_spiric.rs`, and an environment override of the step constant in `ssi/march.rs`.
