# Round 1, B: the point skin is the right definition, and it still allows one wall

**Position now: I move to A's definition, and keep one wall per arc.** The wall interpolates corresponding *points* (A's point skin), written in a form that is C¹ by its knots, so no seam is cut inside an arc. The two answers combine at u-degree `2n + 1`, where `n` is the number of distinct weight functions among a wall's sections. I withdraw the quartic as the recommendation; it is now the fallback if the degree proves infeasible.

**What moved me (sure).** Doubling every weight of one section leaves that section's curve and parametrization unchanged, and moves the wall under homogeneous interpolation. DESIGN `[intrinsic.contingent]` rules that out by name: nothing is decided on "how a value was spelled". I had only made arcs well behaved.

**Did A answer my argument?** In part.
- *My cut argument stands, and A agrees with it* (A's answer 5): a C¹ carrier needs no cut under Ev's rule, and dropping the cut does not reverse PR 5913. A sets it aside at degree `3n`; the price is `2n + 1`.
- *My case for the quartic over the cubic falls.* It was that the cubic's factor bends the wall. Under the point skin any factor cancels, so that reason is gone.
- *A's attack on lifts hits the cubic, not the quartic.* The quartic has no free number, and its weights stay in 0.97–1, so through three sections it cannot reach a pole. This no longer matters to the choice.

## 1. Should the body depend on a section's weights? No.

Distance from the point skin at matching parameters, v-degree 2, on a chord of 2 (numpy model):

| Sections | Today | Quartic |
|---|---|---|
| 90°, 200°, 120° | 0.047 | 0.005 |
| 60°, 170°, 110° | 0.035 | 0.006 |
| 20°, 340°, 100° | 0.371 | 0.047 |

- **For arcs my form meets the principle only in part.** An arc's weights are then fixed by the arc, so nothing invisible reaches the body. The shares still vary slightly for no reason an author could state.
- **For a rational spline it fails.** I put one quadratic span with weights 1, 2, 1 between two arcs. Scaling its weights by 2 moves the wall by 0.24, and by ½ moves it by 0.30. The point skin does not move.
- **It can also open the body (sure in the model).** A strut is the shared side of two walls. If one section's spline has end weight 2 and its neighbour's curve has 1, homogeneous interpolation gives the two walls *different* strut curves: 0.037 apart in my example, and 0.070 with end weight ½. The point skin gives both the same curve. Neither first report said this, and it matters most for the spline segments now landing.
- Scaling end weights to 1 would close the strut and remove the scale. The interior weights would still set the shares.

## 2. One wall or several, and the combination

Let `W(u)` be the product of the distinct section weight functions, and `S` the point skin. `S` is already C¹ in u at each sub-arc joint; only `W` has a slope jump there. So the whole wall needs **one** positive factor `e(u)`, linear on each span and 1 at both ends, that makes `e·W` C¹. Then `e·W·S` is C¹ and each joint knot drops to multiplicity `degree − 1`.

- **Degree `2n + 1`** (checked: for n = 3, degree 7 fits to 1·10⁻¹³ and degree 6 does not). It is `2n` where a wall has no interior joint, since `e` is then 1.
- **`e` always exists and is positive (sure):** each slope jump of an arc's `W` is downward, so the small tridiagonal system for `e` is an M-matrix. The combined weight reaches down to 0.11 on 300°/200°/340°. That affects conditioning and not the body.
- `2n` is the least degree for the point skin at today's parametrization (likely): the weight functions of different sub-arc angles share no factor.

| Final state | Faces follow | Body free of weights | u-degree |
|---|---|---|---|
| A as written: points, cut at each joint | the sub-arc constant | yes | 2n |
| Mine as written: homogeneous quartic, one wall | the author | no | 4, always |
| **Combined: points, one wall** | the author | yes | 2n + 1 |

The combination is better than either as a final state (likely). Circles, station sweeps and equal arcs have n = 1, so they become one cubic wall. Polynomial splines and lines add nothing to n. An authored rational spline adds its own degree for each distinct weight function, and keeps any cut its own knots require.

**What neither fixes:** the wall still jumps as a section's arc crosses the sub-arc ceiling, because the correspondence shifts. In my example it is 0.026 for both, against 0.070 today. The author's own smooth joints whose tangent turns also still crease; my first report's row stands.

## 3. Readers: final state against feasibility

**Properties of the final state**
- *Both answers and the combination:* `IsoArc`'s certificate must stop comparing held weights with `1, w, 1`. One check serves all of them: with the row `(N, F)` and the circle's own form `(n, w)`, bound `|w·N − F·n| / (F·w)` by its Bernstein coefficients. It accepts any common factor and any refinement, so the wall need not hand over its section curve, as A proposes.
- *A and the combination:* **degree grows with the author's sections, and there is a hard stop in the code today** (sure, read not run). `geom-brep/src/patch_bound.rs` refuses a rational direction above degree 18 (`DegreeAboveCeiling`), because its second partials are read at `3p` against `QUOTIENT_MAX_DEGREE = 56`. So a wall through 10 differing arcs refuses under A (degree 20), and one through 9 under the combination (degree 19). My quartic never does.
- *One wall (mine and the combination):* a wall may turn through 360° and close in u.
- *A alone:* keeps the joint struts, the joint pins, and the `SubArc` names with their selector defect.

**Feasibility, each with its smallest probe**

| Claim | Probe |
|---|---|
| Readers are usable at degree 5–7 and up to 18 | No skin change. Take one of today's arc walls, multiply its homogeneous net in u by a positive polynomial to reach degree 3, 5, 7, 13 and 17. Time `patch_cells`, the mesher's patch and the quadrature on each, and record refusals. The locus is unchanged, so any change is degree alone. |
| A 360° C¹ wall certifies | Build one cylinder wall directly as a `NurbsSurface`, cubic with double knots. Call the embedding check's self-pair, the mesher and mass properties on that face. The volume has a closed form. |
| A whole body with such a wall finishes | On a scratch branch, write the arc in `segment_curve` as my closed-form quartic, and teach `IsoArc` the check above. Loft two equal circles, then 60°/170°/110°. The quartic exercises one wall without needing the point skin. |
| A circle pinned at its own vertex | The same branch, on the existing one-segment pinned-circle fixture. |
| The point skin closes the row | On the same branch, form the common weight before the v-solve and loft 60°/170°/110°. |

## What I would do on each result

1. *Both hold:* the combination.
2. *Wide walls fail, degree holds:* A as written, with one wall as a later change. A is right that the two are separable.
3. *Degree fails at small n:* the quartic, with every section's end weights scaled to 1. Say plainly that the principle is then met only approximately.

**For Ev this is two questions, in order:** is a loft's wall the interpolation of corresponding points; and is an arc then one wall? The first stands without the second. The degree stop at 9 or 10 differing arcs belongs in the first question's text, because a user can reach it.

**Confidence:** the definition, sure; the combination over A, likely; degree `2n + 1`, sure for arcs; usability at that degree and of 360° walls, unsure until probed. My numbers are from a numpy model (`r1.py`, `r2.py` in `/tmp/claude-0/s/048966761900/scratchpad/d2a`), not from the kernel.
