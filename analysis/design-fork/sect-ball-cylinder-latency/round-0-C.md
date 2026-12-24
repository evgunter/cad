# Designer C: what a curved boolean owes before it answers

## Recommendation

**1. A boolean owes a proof only of what the geometry leaves unknown. Where the curve in which two
surfaces meet has a closed form, that form is the edge, and nothing about it is found, fitted or
measured.** A cylinder or cone against a sphere, cylinder or cone has one. The kernel already
computes it and then discards it. Make it a curve kind, as the spiric is. (`sure` on the diagnosis,
`likely` on the kind as the answer.)

**2. "Fast enough" is stated by lane, not as one figure.** An operation whose section curves all
have closed forms costs what the existing kinds cost today: 0.02 to 0.09 s on this box, at any ε.
An operation whose curve must be found is priced by the arc in the bench, and what it owes is
unchanged. (`likely`) The 0.5 s figure is then not needed for this pair, and for found curves it
stays a placeholder that nobody has derived (`unsure` on any figure there). Nothing here weakens
the promise that an answer called proved is proved.

## The premise, checked

The brief says that what is left is "mostly the first computation of each thing". That is true, and
it is not the finding. Of ball ∪ rod's 27.1 × 10⁹ instructions (the profile beside the brief):

- **Finding the answer is under a thousandth of it.** The march (`march_both_to`) is 0.012, the fit
  (`Fitted::of`) 0.004, and the closed-form count of the components (`ruling::coverage`) 0.008.
- **The rest proves things about a spline.** Each of the two loops is a periodic cubic of about a
  thousand spans (1,992 span cuts at the interval scalar; about 4,000 control points on the result's
  curves). Every reader pays by the span, in interval arithmetic: about 25 million interval
  products, which are 20.6 % of the operation.
- **The spline stands for a curve the kernel already holds in closed form.**
  `pair_section/ruling.rs` reads each ruling of the cylinder against the sphere: "it meets the
  partner where a quadratic in the line's parameter vanishes, in closed form", and "`Δ > 0` over the
  whole turn is two loops, one per sheet". It encloses both meetings and their velocity, uses them
  to count the loops and seed the march, and keeps nothing else.

So the issue is evidence of **a locus stored one rung lower than the design puts it**. The cost is
the size of the stand-in, and ε sets the size: a cubic within ε needs spans in proportion to
ε^(−1/4), which is the row's "about 7× from the default ε to 1e-12".

**Measured here** (one box, release, default ε; instructions are the whole process's, by callgrind):

| operation | section curves | seconds | 10⁹ instructions |
|---|---|---|---|
| ball ∪ brick | circles | 0.02–0.04 | 0.18 |
| ball ∪ coaxial rod (cylinder × sphere) | circles | 0.03 | 0.15 |
| torus − brick, plane parallel to the axis | spiric ovals | 0.03–0.09 | 0.41 |
| ball ∪ rod, off axis | fitted cubics | 2.4 | 27.1 |

The spiric is the fair comparison: a quartic with no rational form, written with one square root
in the torus's own angle, whose area and flux are elliptic integrals enclosed by certified
quadrature. The off-axis cylinder × sphere curve is the same kind of object and costs 66 times as
much. (Ball ∪ stub, also fitted, took 1.8 to 2.1 s.)

**A later operation pays for the fitted loops again**, which the row does not hold: a small brick
united onto the result, touching nothing curved, takes 1.36 s on ball ∪ rod's result and 0.015 s on
ball ∪ brick's. That is DESIGN `[operations.local]`'s *Not yet*.

## The rule, and where ratified text already states it

No new principle is needed. Three ratified texts say it, and the table that routes pairs does not
follow them:

- DESIGN `[edges]`: "The selector asks one question of the geometry: is the curve known in
  advance?" and "What is measured needs its margin; what is true by construction is not measured."
- `crates/geom-brep/README.md` C1: the curve "is stored in the most exact form that the pair of
  kinds allows", and rung 3 is where "no closed form is known".
- `docs/CURVED-SPIRIC-DESIGN.md` (its header says ratified on PR 1858): "The section is a quartic
  with no rational form, so it is a curve kind of its own... That is what the closed list of kinds
  is for: a kind for each configuration that has an exact form."

**Text I would change**: C1's list of kinds and its rung 2, C5's table ("Rung 3: every other pose
of the analytic kinds"), and the curve kinds listed in DESIGN `[surfaces]`. C1's and C5's wording
is an agent's condensation (`a94b23380e8`, 2026-12-23). Fork-log rows 100 and 279 took "at its C5
rung" as given for this pair, and I found no ruling that these pairs be fitted.

## The answers, as final states

**A. The ruled section is a curve kind (recommended).** A *ruling* is a straight line of a cylinder
or cone, and `φ` is the angle that picks it. Along the ruling at `φ` the partner quadric's equation
is `a(φ)t² + 2h(φ)t + c(φ) = 0`, so the section is two *sheets*
`P±(φ) = base(φ) + t±(φ)·dir(φ)` with `t± = (−h ± √(h² − ac))/a`. The kind stores the two surfaces
and the sign. Its parameter is `φ`, the ruled side's own chart angle, as the spiric's is the torus's
minor angle.

- *Makes true*: the edge is exact and its size does not depend on ε. Nothing is marched or fitted.
  The carrier's three proofs (on both surfaces at samples, between samples, one branch in its tube)
  hold by construction, as for a circle. The image on the ruled side is `(φ, t±(φ))` exactly.
- *Scope*: the regime where the discriminant is positive round the whole turn, which is two closed
  loops: a rod through a ball, a cross-drilled bore. Both timed shapes are in it.
- *Leaves on the fitted lane*: one loop made of both sheets joined at two branch points (a rod
  breaking out of the ball's side), where `φ` turns back and is no parameter. The spiric has the
  same regime and refuses it. Here the pose picks the lane before any curve is made, which C5
  allows. Also a torus in general position (a quartic in `t`) and every spline.
- *Consequences*: each exhaustive match on curve kinds gains an arm (the spiric touches 122 source
  files), area and flux are certified quadrature in `φ`, and STEP export writes a certified spline.
- *Reversible*: yes, by routing the pose back to rung 3. Its spec settles one arm or one a pair.

The other coherent states, and why each lost:

- **B. Keep the spline, and certify it against the closed form.** The sweep's enclosures replace
  the tube walk (`one_arc_r3`, 23 %). The curve is then held twice, a formula and a spline kept in
  step by proof, and every later reader (the join 17 %, the result gate 37 %, each later operation)
  still pays by the span and by ε. I estimate 2.4 s to about 1.5 s (`unsure`). It is the right
  lever for the regimes that A leaves fitted.
- **C. Answer first, prove after.** The operation returns an unproved candidate at once. DESIGN
  `[edges]` already allows it ("a preview may march uncertified"; commit `c7155964c79`, 2026-07-19,
  whose log says Ev ratified it), and nothing builds it. It moves the wait and removes none of the
  work: a script, an export or a rebuild still waits for every proof, and an unfinished body is a
  state that every consumer must take or refuse. It is an interactive client's service (DESIGN,
  Band 1), worth building for found curves, and hard to reverse.
- **D. Owe less**: drop the one-branch proof, or the result gate's re-reading. `[edges]` makes
  completeness an obligation (a missed small loop is silent), and `[failure.taxonomy]` runs in
  release any check whose removal would ship a wrong result. Under A both become cheap.
- **E. No fitted curves at all**: every intersection edge is evaluated from its two surfaces by
  iteration. It is the general form of A. Where there is no formula, every enclosure becomes an
  interval Newton solve, which I could not price (`unsure`). Not now.
- **F. Leave as is**: coherent only without the target (about 2.3 s remains, by the row's sum).

## Worked example

The ball has radius 1 at the origin, and the rod has radius 0.3 about the line through `(0.1, 0)`.
On the rod, at angle `φ` from the direction away from the ball's centre, the section is
`z = ±√(0.90 − 0.06 cos φ)`. The root is positive for every `φ`, so there are two loops.

- *Today*: the kernel reads that formula to count two loops, marches each from a seed, fits a cubic
  of about a thousand spans, and spends 8.9 × 10⁹ instructions proving that the cubic is within ε
  of both surfaces and alone in its tube. The join and the gate read it for about 15 × 10⁹ more.
- *Under A*: each loop is the formula with its sign. I expect the spiric operation's cost, under
  0.1 s (`likely`: the spiric is measured, and this kind is not built).

## What "fast enough" should mean

1. **Closed-form lane**: the cost does not depend on ε, and is within a small multiple of the same
   operation against planes (0.02 to 0.09 s measured). A bench row holds one operation a kind pair.
2. **Found lane** (a torus in general position, splines, the regimes A leaves): what is owed stays,
   and the cost is per arc, stated in the bench. Four means reduce it, and none needs Ev: the fit's
   order (by the order of the error alone a quintic within 1e-9 needs about a fifth of the spans,
   `unsure`, not measured); B's bounds; proving arcs in parallel (DESIGN `[determinism]`'s indexed
   map); and the interval product, about 230 instructions a call.
3. **A user feels the edit, not the operation**, so `[operations.local]` is part of the budget: a
   later operation costs nothing for a curve that it did not touch.

## For the orchestrator

- **Not checked**: that the off-axis edge carries a witness selector today (I read the march's
  seeds, not the stored description); that PR 1858 ratified the spiric page (its header says so);
  the span count for each loop beyond the two counts given; any timing at ε 1e-12.
- **Off the question**: the 1.36 s second operation is a curved witness for the P0 row
  `work/perf/a-chain-of-cuts-re-checks-the-whole-body-at-every-cut.md`, whose own witness is
  planar. I filed nothing, since nothing of mine is committed.
- My checkout holds the throwaway `crates/sweep/src/bin/bc2.rs`. No process of mine is running.
