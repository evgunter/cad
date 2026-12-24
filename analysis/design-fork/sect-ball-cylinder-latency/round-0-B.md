# What a boolean on curved faces has to compute, and how fast is fast enough

## Recommendation

**Keep every certificate, before the answer, at the precision it has. Make the thing they certify small: a fitted section
curve gets as few spans as its own certificate allows, instead of one span per step of the march that found it.**

A *fitted section curve* is the spline stored for the curve where two surfaces meet, when the kernel has no curve kind for
it (C1's rung 3). A *span* is one polynomial piece of it. Every stage in the profile (the tube that proves one branch, the
image on each face, the edge's contact, the side reading, the foot search) does a fixed amount of work per span, so span count
is the cost. Ball ∪ rod's two loops hold **994 cubic spans each**. I refitted them in a throwaway build and changed nothing else:
the same certificates ran at the same ε, none skipped, and the operation returned a finished body.

| ball ∪ rod, ε = 1e-9 (default), one thread | spans a loop | instructions, whole process | seconds (noisy) |
|---|---|---|---|
| today | 994 | 27.1 × 10⁹ | 2.3–3.1 |
| cubic, spans spread evenly | 270 | 8.2 × 10⁹ | 0.80 |
| **quintic (degree 5)** | 64 | 3.6 × 10⁹ | 0.36 |
| **quintic** | 48 | **2.9 × 10⁹** | **0.26–0.29** |
| for scale: the coaxial rod, whose section is two exact circles | – | 0.17 × 10⁹ | 0.016 |

Confidence: `sure` that span count is the lever (measured end to end); `likely` on degree 5 as today's means; `likely` that
open arcs and spline walls gain alike (same fit, not measured).

**Fast enough**: *an operation's cost is set by its geometry, and hardly by ε or by how a curve happens to be stored.* Today's
mark: an ordinary boolean with one fitted section takes at most 5 × 10⁹ instructions on one thread, about 0.5 s on the box measured,
at every admitted ε. It is a reported figure, not a CI gate. Reasons under "The target".

## The premise, corrected

1. **"What is left is the first computation of each thing" is true of the certificates and misses why they cost.** They are first
   computations on a curve cut about 3.7 times finer than a cubic needs, and 20 times finer than a quintic needs. A calculation
   outside the kernel (Hermite fits, residual ≤ ε/4) puts the rod's loop at 268 cubic, 40 quintic or 13 degree-7 spans.
2. **It is also not wholly true.** The edge contact reading (3.4 × 10⁹, 13 %) ran on spline edges **44 times for 4 distinct arcs** (same walls,
   same ends), 11 each, counted by hashing its inputs. That breaks `[one-way.places]` ("a fact is kept with its support") on its own account.
   `work/embedsmooth/an-edges-contact-is-read-twice-at-each-check.md` covers part of it. Worth fixing, but not the answer: at 48 spans
   the whole operation is already cheaper than that stage is today.
3. **The question "which certificates, at what precision, in parallel" is one level too high.** The certificates are sound and
   wanted. The layer below hands them a curve in the wrong size.
4. **It is not only this pair's problem.** Same build, unequal crossing cylinders and ball ∪ torus cost more than ball ∪ rod (below).
5. **ε 1e-12 is no longer admitted** (`EPS_MIN` ≈ 1.37e-12 at K = 10). A run asking for it through the environment
   falls back to the default with nothing printed by the timer; mine showed the 1e-9 span counts. Fine-ε figures should be taken at 1e-11.

**Where the excess comes from.** `fit_branch` and `fit_loop` (`geom-brep/src/ssi.rs`) interpolate a cubic through *every* point of the
march, and make each point a knot. The march's step rule (`SSI_STEP_DEVIATION`) is a Taylor-remainder bound, 16 times looser in error than
the interpolation bound it stands for, aimed at 0.02 ε. So one number does two jobs: how densely to sample while following the
curve, and how to store it. `fit_branch`'s own comment calls compacting the result "a profiled optimization for a later PR". That profile now exists.

## The design

- **Following and storing are two things.** The march's points are evidence: dense, cheap (12 × 10⁶ instructions, 0.04 % of the
  operation), and dropped after the fit. The stored curve is chosen from them.
- **The fit picks its spans by measured miss.** Start coarse, measure the distance to both surfaces at `f64` between the knots, and halve only the
  spans that miss. Knots go where the curve needs them, so a tight stretch does not refine the rest. The certificate then runs once. If limb 1
  or 2 refuses a span, that *span* is halved, where today a *sample* is added (C3: "More samples go only where the certificate asked for them").
- **It aims well below ε**: a tenth, today. (The march's 0.02 ε is set against a looser bound.) Later readers compare the curve with other faces at the band, so a fit that uses up ε leaves
  them undecided: I saw one such refusal, in a near-tangent pose at degree 7 with 64 spans. At degree 5 a
  tenfold tighter aim costs 1.5 times the spans. By the calculation in premise 1, a tenth of ε is about 47 even spans for the rod and 100 for the stub.
- **Degree 5 today.** Spans grow as ε^(−1/(degree+1)): 100 times finer costs 3.2× as cubic, 2.2× as quintic, 1.8× at degree 7. Degree 7
  has fewer spans but dearer ones, and its times were no better; it also needs a longer table in `gauss_rule`
  (`props/loop_area.rs`, which stops at 5). Quintic needed **no change in any reader** outside the periodic curve type itself.
- **The closed loop stays one kind of curve.** `PeriodicNurbs3` becomes a periodic spline of odd degree, C⁴ at degree 5, still with no start.
- **One fit rule for every fitted curve**: loops, open arcs, and the images on spline walls, which take their knots from the curve.
  At the `Interval` scalar nothing changes in kind: C6 already has `f64` choose the structure and the certificate evaluate against it.

### What it makes true

| Union | today, 10⁹ instructions (s) | quintic, 96 even spans |
|---|---|---|
| ball, stub | 21.4 (1.6–2.0) | 5.0 (0.47) |
| two crossing cylinders, radii 0.5 and 0.3 | 36.8 (4.5) | 6.6 (0.84) |
| ball, torus | 33.7 (3.1) | 7.7 (0.73) |
| ball, rod near tangency (0.03 short of leaving the ball) | not counted (2.9) | 18.6 (1.9); at 160 spans 0.80 s |
| ball, rod at ε = 1e-11 | 3143 spans (7.6–8.4) | 128 spans: 0.56 s; degree 7, 48 spans: 0.53 s |

- ball ∖ rod takes 5.0 and ball ∖ stub 5.0 at 96 spans (0.46 and 0.43–0.58 s). My spans were spread evenly from one count for all poses, so these are not the best
  a fit can do: the rod passes at 40, and the near-tangent pose wants its knots bunched.
- Results keep their faces and edges. Volumes agree to about 1e-7 relative or better, on a quadrature that I did not run to a tighter pad.
- What it leaves: near-tangent poses stay dearer, and crossing cylinders and ball × torus stand at or just past the mark
  unless knots placed by miss save something (`likely`, not measured). At 48 spans the walk that proves one arc per tube box is the largest stage (0.60 of 2.9), then the side reading (0.48).
- Reversible: the certificate judges whatever curve arrives, C6 forbids topology from reading a knot count, and nothing stores the rule.

## Ratified text to change

All in `crates/geom-brep/README.md`; these need Ev.

- **C1, add**: "*A fitted curve is as small as its certificate allows. Its spans come from the curve's shape and the tolerance, never from
  the steps of the search that found it.* Today's means: degree 5, each span halved until it is within a tenth of ε of both surfaces."
  It follows from `[intrinsic.contingent]` (how a curve was enumerated is not a fact about it), `[simple]`, and `[operations.local]` (work
  grows with what changed; this adds: and not with how it is stored).
- **C1 and C11, "periodic cubic" → "periodic spline".** Ev approved the periodic carrier (PR 7042, `DESIGN-FORK-LOG.md`
  row 279) on the question of where periodicity lives. Nothing in that row argues for degree 3.
- **C3's bullet on samples**: say spans, as above.
- **C1's rung 3 says "No closed form is known".** For a ruled quadric against a quadric that is untrue (see alternative 2). Say "the
  kernel has no kind for it", so the text states the real reason.
- `work/perf/plan.md` §1.1 (its latency envelope) calls itself assumed and not ratified. If Ev takes the target, state it there.

## The target

- The row's 0.5 s was an example. The only budget in the tree is PERF-PLAN's assumed one: about 1 s for a committed edit, 50–150 ms
  for a preview while dragging. An edit re-runs every operation downstream of it, so an operation that takes the whole second is too
  slow, and 0.5 s is the most that leaves room for a second one. That makes it a fair **ceiling**, not a comfort level.
- State it in **instructions on one thread**: seconds here swung by a third between runs of one binary.
- State it **at every ε**. At 1e-11 the same click costs 8 s today, and a mark at the default alone would hide that.
- Preview needs 3 to 5 times less again. Do not promise it from this change. Alternative 2 is the known way there.

## The alternatives, each a coherent final state

1. **Answer first, certify after** (or certify in the background). `[edges]` already lets a *preview* march uncertified, but a boolean's result is the
   next operation's operand, and a finished body is the only operand (`AtRestBody`). The state needs a second, unproved body type, and
   a way for a refusal to arrive after the answer. It hides 27 × 10⁹ instructions instead of not spending them. Lost.
2. **An exact curve kind for a ruled quadric against a quadric** (cylinder or cone with sphere, cylinder or cone). Along each ruling
   the partner is a quadratic, so the curve is `base(φ) + axis·(−b ± √Δ(φ))`, with φ replaced by an angle through the branch points where `Δ` vanishes.
   The pose's ruling sweep already reads that `Δ`. The nearest existing case, a torus cut by a plane (`Spiric`), costs 0.77 × 10⁹ (0.08–0.10 s), so this
   is probably three times better than the recommendation on these pairs (`likely`; not built). It lost for now because it does nothing for torus or
   spline sections; `Curve3::Spiric` is matched in 84 source files, which is what a kind costs; and Ev, on PR 5652, doubted "a zoo of rarely
   encountered closed-form curves" and said NURBS must be made usable anyway. These curves are *not* rare, so the objection is weaker here. It adds to the
   recommendation and undoes none of it: ask again if the preview figure is wanted.
3. **Drop the tube where the pose has counted the loops.** C2 allows it where the closed form gives the crossing angle and the clearance. It
   removes at most 7 of 27.1 × 10⁹, serves only counted pairs, and matters little once the tube has 48 boxes. A later simplification.
4. **Run certificates in parallel.** Four cores on today's work give 0.7 s at best, and the largest stage is one or two chains. It
   multiplies whatever the recommendation leaves, so it comes second if at all.
5. **Loosen the certificate or ε.** Changes what "proved" means for speed that is available without it. Lost.
6. **Only fix the step rule and stay cubic.** 8.2 × 10⁹ (0.80 s) at 270 spans, which leaves no margin below ε, and still 3.2 times dearer per factor 100 in ε. A sound first
   landing on the way, not a final state.

## For the orchestrator

- **One question for Ev**: is a fitted curve's size its own property, chosen by the fit and judged by the certificate (yes: C1 as above)?
  The target is a second, separable one. Degree, the tenth of ε and the halving rule are ours.
- **How I measured.** Only the *closed-loop* fit was replaced: n of the march's points, evenly picked, on a periodic spline of the given
  degree, with parameters from the dense polyline's length. The probe, extra poses included, is `probe.patch.txt` beside this report. The numbers
  are callgrind's, whole process (setup is 0.03 × 10⁹).
- **Parameters matter.** They must come from the dense samples' arc length. Chord lengths between a few far-apart points are too rough for degree 5.
- **Too few spans fail in a misleading way in the probe**: it held the count fixed while refinement added samples, so it ran out of steps. A real fit halves spans.
- **Not checked**: open arcs, spline walls, the `Interval` lane, the test suite under the new fit, STEP export at degree 5, and why ball ∪ torus needs more tube boxes than spans.
- **Off the question, not filed**: the 44 contact readings (premise 2; extend the EMBEDSMOOTH row).
- No memory or chat notes were used for any claim here.
