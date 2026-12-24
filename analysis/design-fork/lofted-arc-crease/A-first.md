# Designer report: a loft creases where every section is smooth

## Recommendation (likely)

**A loft's wall is the interpolation, along the loft, of the points that correspond — of the points themselves, and not of the
weighted (homogeneous) control points of whichever rational curve the kernel wrote each section as.** In symbols: with `P_k(u)`
the point of section `k` at section parameter `u`, and `L_k(v)` the interpolation's basis at the stated v-degree, the wall is
`S(u, v) = Σ_k L_k(v) · P_k(u)`. I call this the *point skin*. It is still an exact rational surface, nothing fitted: before the
v-solve, each section's strip is multiplied through by the other sections' weight polynomials, so that every section of a wall
carries one weight function `W(u) = Π w_k(u)` (the product over the *distinct* weight functions on that wall). After that step
every control row has the same weight in every section, which is the case `skin` already interpolates in plain ℝ³ (its
"constant-weight row" lane).

The crease is not a defect of refinement or of the joints. It is the visible end of a larger one: **today
the body between sections is a function of the weights the kernel chose for each section's arc, and a weight is not something
the author wrote or can see.** Under the point skin the wall is smooth across a sub-arc joint wherever every section is, by a
one-line argument (below), and the body stops depending on weights at all.

## Premise check

The brief's and the row's facts reproduce. Three corrections to the framing:
1. **The row asks how to make the sub-walls meet smoothly. The thing to fix is what the wall is defined to be.** Today (`skin`'s
   docs: "interpolates … in homogeneous ℝ⁴") the wall is `Σ L_k w_k P_k / Σ L_k w_k`, where `w_k(u)` is section `k`'s weight
   function. That is a blend of corresponding points with shares proportional to `w_k(u)`. So the body between the sections
   depends on each section's weights, in three ways an author can meet:
   - *the crease* (the row): `w_k` has a derivative jump at a sub-arc joint, a different one in each section, so the blend's
     shares kink there, and with them the surface;
   - *a scale nobody sees*: multiplying every weight of one section by 2 leaves that section's curve, parametrization and all,
     exactly as it was, and moves the lofted wall. Arcs hide this because the standard form fixes end weights at 1; a rational
     spline segment (`work/splinewall/`, `work/newverbs/`) arrives with whatever scale its author or file had;
   - *a jump at the ceiling*: a 95° arc is one sub-arc (weight 0.84 at its middle), a 96° arc two (weight 1 there), so at
     v-degree 2 or more the wall jumps as a dimension crosses 95.6°. The module doc's "the produced NURBS *is* the definition"
     is what lets this through: it makes a representation's free numbers part of the body. (Its commit is `2bd911d56184`; I did
     not trace its PR. `[intrinsic.contingent]` is the clause it runs against.)
2. **`skin` already holds the principle, as a special case.** A control row whose weight is one constant in every section is
   interpolated in ℝ³, and the doc proves the two lanes agree there. The homogeneous lane is what is left when the weights
   differ, and it is the only lane that creases. The recommendation removes the second lane; it does not add a mechanism.
3. **PR 5913's premise was half true.** Its Decision 2 described the sub-arc joint as "a C⁰ knot where the surface is
   geometrically smooth". That holds only where every section has the same sub-arc weights. Otherwise the surface was creased
   before any cut. Ev's ruling ("S": cut where the carrier is not C¹ by its knot structure) does not depend on that premise and
   I leave it alone.

## Why the point skin is smooth at a joint

`∂S/∂u = Σ L_k(v) · P_k'(u)`. The row records that every section's arc is C¹ *as a curve of points* at every joint in the shared
parameter (equal sub-arcs over equal knot spans, and knot insertion keeps it). A sum of C¹ functions is C¹, so the two walls
either side of a joint share `∂S/∂u` and `∂S/∂v` along the whole seam, at every v-degree and any number of sections. No
condition on weights appears, because weights do not appear.

Measured (a numpy model of the arc strip on a fixed chord, three sections, quadratic in v; `d2b/exp.py`, `exp2.py`;
finite-difference floor about 2·10⁻⁴°):

| Sweeps | homogeneous skin (today) | point skin |
|---|---|---|
| 90°, 200°, 120° | 4.47° (kernel: 4.65°) | 0.0002° |
| 60°, 170°, 110° | 5.38° (kernel: 5.05°) | 0.0002° |
| 100°, 160°, 130° | 1.92° (kernel: 1.84°) | 0.0002° |
| 120°, 180°, two sections | 0° | 0.0002° |

## The answers as final states

**1. The point skin (recommended).**
- *Makes true:* the body is a function of the sections' parametrized curves and nothing else; a seam inside a smooth arc is
  smooth along its whole length; one interpolation lane; the "non-positive interpolated weight" refusal at `skin`'s door becomes
  unreachable (a product of positive-weight polynomials is positive), so it can go.
- *What moves:* only walls at v-degree 2 or more whose sections differ in weight function. At v-degree 1 (two sections, every
  slab) both skins put the point on the chord between `P_A(u)` and `P_B(u)`, so the point set is the same and only the wall's
  v-parametrization differs. Concentric circles, every station sweep (one section repeated) and every all-line loft are
  bit-for-bit candidates to stay, since one shared weight function needs no multiplying. On the row's fixture the two bodies
  differ by up to 4% of the arc's radius.
- *Cost in the final state:* the u-degree of a wall is 2 per distinct arc weight function among its sections (three differing
  arcs: degree 6; `n` differing: `2n`). Each wall is one Bézier span in u, since the cut at every joint stands, so the product
  is per wall and adds no knots. High degree loosens every control-net bound. I could not measure what the readers do at degree
  8 or 12 (no build). **This is the claim to test first; if it fails, say so separately — it is feasibility, not ranking.**
- *Leaves possible that should not be:* the jump in *correspondence* at the ceiling (below).
- *Reversible:* yes; it is one step before the solve.

**2. The degree-3 lift (the row's A and B).** Each section is multiplied by a positive factor that makes its homogeneous curve
C¹, and the homogeneous skin is kept. It cures the crease and nothing else in premise 1, and it adds to it:
- the factor is not determined: two numbers per section per arc are free (the row: "the first factor is free and can balance
  them"). Under a homogeneous skin those numbers move the body. Whatever rule picks them is a rule nobody can state in the
  author's terms;
- the factors grow geometrically along the arc (each joint adds `4(1 − cos(h/2))·e` to the factor's slope; the row measured 14
  over six spans). The blend's denominator `Σ L_k w_k` has negative `L_k` at v-degree 2 or more: through three sections it
  reaches zero when one section's weight is 9 times the others' at some `u`, and is negative at 14 (computed). So a lift
  balanced badly puts a pole in the wall, and one balanced well is safe by a margin that shrinks as sections are added. (likely;
  the threshold is exact for three sections, the reach of real lofts is not measured.) B, the lift only where needed, also gives
  one wall kind two representations.
- Note: under answer 1 the lift is harmless — the factor cancels — so it stays available as pure representation (see 5).

**3. Re-weight within degree 2 (the row's C; also one it did not list).** Every arc can be written as pieces of its single
rational-quadratic parametrization (angle `= 2·atan(tan(θ/4)·(2u − 1))`), one polynomial curve in homogeneous space, so no joint
creases under today's skin. It loses: on a wide arc the parametrization is badly uneven (at 340° the middle half of `u` covers
320°), a correspondence no author would recognise, and the scale defect stays.

**4. Leave it: the crease is the loft's body (the row's D).** Coherent only if the homogeneous skin is the loft's meaning.
Premise 1 says why it should not be: the refusal would then turn on the kernel's sub-arc weights. It also never builds: the
crease's sign alternates along a seam.

**5. One wall per arc, with no cut** (not recommended now, but not what the row says it is). Under the point skin the body no
longer depends on the representation, so whether a wall is cut at a joint becomes a question about the carrier only. Lift each
section to be C¹ by its knot structure (degree 3, double knots) and the ratified clause, read as written ("except where a face
or edge carrier is not C¹ by its knot structure"), asks for no cut: a lofted circle is one wall. That follows Ev's rule rather
than reversing it; Ev's stated reason for S was that readers should not carry edge logic for something not called an edge, and a
C¹ carrier needs none. The price is u-degree `3n` and C¹-only charts. I would not take it now; I note it because answer 1 makes
it a later, separable choice, and the lift-and-homogeneous answers do not.

## What is left open by the recommendation

- **The correspondence inside an arc still follows the sub-arc count.** `P_k(u)` is each sub-arc's symmetric rational
  parametrization, exact in angle fraction at the joints and up to about 1° off between them. Crossing the ceiling in any
  section changes the face count (ratified, PR 5913) and also moves that section's corresponding points by up to about 2% of its radius (measured,
  two sections). No rational parametrization is uniform in angle, so this cannot be removed exactly; it can be made to happen in
  one place. I lean (unsure) to give corresponding arcs one sub-arc count, the widest section's, so that joints sit at the same
  angle fraction in every section and the row's fixture is three walls and not four. That is the loft's match to state
  (`crates/sweep/README.md`, "A loft's correspondence is written on the loft"), and belongs with
  `loft-corresponds-sections-by-segment-not-by-run`, not in this decision.
- **The v-parameters must be read before the multiplying step.** They are chord lengths over control rows (`strip_parameters`);
  the multiplied net's control points are not near the curve. Read off the sections' own nets, as today, they stay a function of
  the section set (`loft_v_is_the_section_set`).
- **The arc rim's image.** `Pcurve::IsoArc` maps arc angle to chart parameter. That map depends only on `P_k(u)`, which the
  point skin does not change, so the map survives as written. What breaks is its certificate's exact comparison of the row's
  held weights with the chart's: the boundary row is now the arc times a polynomial. The wall has to hand the certificate its
  section curve (`LoftGeometry::sections` holds it) rather than have it re-read from the net. The lift owes the same and also
  changes the row's degree. Not checked in code beyond the variant's docs.

## Ratified text

- DESIGN `[topology.conventions]` ("a cut … where a carrier is not C¹ by its knot structure"): unchanged. Provenance: Ev's own
  words on PR 5913 ("S, then"; "it mostly suffices to add 'except when not C^1'").
- `crates/sweep/README.md`, "Where a loft's walls are cut": gains the wall's definition (the first sentence of this report) with
  the common weight function as today's means. This is new binding text about what a loft builds, so it is Ev's.
- `skin.rs`, "The produced NURBS is the definition": reword to "the point skin is the definition; the NURBS is its exact
  representation". Agent-written module doc, not ratified.

## For the `[ev]` PR

One question: *is a loft's wall the interpolation of corresponding points (so the body cannot depend on the weights a section's
curve was written with), at the price of walls whose degree around the section grows with the number of differing arcs?*
Principle: `[intrinsic.contingent]`, and `[one-way]` (the representation is derived from the definition, never the reverse).
Worked example: the row's 60°/170°/110° loft — today 5° of crease and `MixedDihedral`; under the proposal three sections' arcs
give two degree-6 walls meeting smoothly, so the seam is no mixed dihedral (that the body then finishes is untested).

## Confidence, and what I could not check

- Sure: the point skin is smooth at joints and independent of weights (argument and model); v-degree-1 point sets are unchanged.
- Unsure, unmeasured: that the readers cope with u-degree `2n`. Likely: the lift's pole risk on real lofts.
- Not read: `loft.rs`, `loft/stacking.rs`, the tests past their headers, and the station sweep's use of `skin`.
- The row's fixture refuses under every answer (its end struts are mixed in fact, as the census says); re-pin on 60°/170°/110°.
- One `git log -S` I ran in the read-only tree set off git's background auto-pack there; no working file changed.
