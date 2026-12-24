# Round 1, designer A: points interpolated, over B's knot-free arc

**Position now (likely): both, combined. The wall is the interpolation of corresponding points (mine), and an arc is written with no C⁰ knot so a lofted arc is one wall (B's).** I move on the second half and hold the first. B did not answer my argument; B's report does not raise it.

Terms. *Homogeneous skin*: today's rule, which interpolates the weighted control points, so the wall is `Σ L_k w_k P_k / Σ L_k w_k` (`P_k(u)` section `k`'s point, `w_k(u)` its weight function, `L_k(v)` the v-basis). *Point skin*: `Σ L_k P_k`. *B's quartic*: each sub-arc's quadratic multiplied by `2 − W(t)`, giving a degree-4 form with the same points at the same parameters, weight 1 and weight-slope 0 at each end, hence C¹ by its knots.

## 1. Should the body be free of the weights? Does B's form meet that?

Yes it should, and B's form does not; it makes the dependence small for arcs and leaves it whole for anything else.

- **For arcs it is small, not zero** (sure). B's own table: the quartic's weights run 0.979 to 1 where today's run 0.854 to 1. The wall is still a blend with shares `w_k(u)`, so the wall still shifts between sections, by about 1% of their separation at these weights and by an amount that follows the sub-arc count. At the ceiling (95.6°) the weight function changes shape, so the wall still jumps there at v-degree 2 or more, and under B it does so with no change of faces to mark it.
- **It is small only because B chose the factor well.** The factor `2 − W` is one of infinitely many that give a C¹ form. B's own comparison shows the choice moving the body: the cubic variant "bends the wall between sections more (0.19 against 0.04)". A body that differs between two exact writings of the same section is the defect I named, measured by B.
- **A section whose weights are not the kernel's** (sure, algebra). Take a rational spline segment and multiply all its weights by 2. Its curve and parametrization are unchanged. Under the homogeneous skin that section now carries double share everywhere, and the wall moves toward it at every `v` between sections. Through three sections at v-degree 2 a ratio of 9 puts a pole in the wall. No normalisation rescues this in general: fixing one end weight at 1 leaves the other end's free, and equalising the two ends is a change of parameter, which is the author's correspondence. B's form has nothing to say here, since its factor is built from an arc's angle. Under the point skin the scale cancels.
- **What B did answer** is my objection to the row's lift (growing factors, pole risk): B's factor is local and its weights stay near 1, so that objection does not apply to B's form. I withdraw it against B.

One correction to my own report, from B's "What this leaves". My smoothness argument needs each section C¹ *in the shared parameter*, which sub-arc joints are. At a joint the author wrote (a line meeting an arc smoothly), the two sides' speeds are in a different ratio from section to section, and the point skin creases there exactly as the homogeneous one does. B is right that this is a matter of the match, and right to file it apart.

## 2. One wall per arc against one per sub-arc; do the answers combine?

- **I move to one wall per arc** (likely). The fact that moves me: B exhibits a local, closed-form writing of the arc that is C¹ by its knots and keeps every point at its parameter. My report listed the uncut wall as a later option at degree `3n` behind a solve along the arc. With B's form the cut at a sub-arc joint exists only if a removable knot is kept, so the face count would follow a storage choice. I agree with B that this obeys Ev's rule on PR 5913 and changes only the consequence Ev accepted, so it is Ev's to confirm.
- **Under my answer alone** (points, cut kept) each sub-arc wall is one Bézier span of degree `2n`, `n` being the number of sections whose weight functions differ, and a lofted circle stays four walls that meet smoothly.
- **Under B's alone** an arc is one wall of degree 4 at any number of sections, and the body keeps the weight dependence above.
- **They combine**, because under the point skin a factor on a section cancels, so the writing is free. Each section is brought to one weight function `Ω(u)` that is C¹ by its knots. Two means: (i) the product of B's quartic weights, degree `4n`; (ii) the product of the quadratics' weights times one correcting factor per sub-arc span (a cubic with value 1 at both ends and prescribed slopes), degree `2n + 3`. I did not check (ii)'s positivity on wide arcs. Where all sections share one weight function, which covers concentric circles and every station sweep, nothing is multiplied and the wall is B's quartic as B builds it.
- **Is the combination better than either?** As a final state, yes: it is the only one of the three where the body is a function of the sections' curves alone *and* the faces are the author's. Its price is the highest degree of the three, and whether readers bear it is the open measurement below. Struts are safe under it: at an arc's ends every weight is 1, so the end row is the vertices interpolated in ℝ³, the same row the neighbouring wall holds.

## 3. Which readers each asks more of

Properties of the final state (no measurement needed):

| | Points, cut kept | B's quartic | Combined |
|---|---|---|---|
| u-degree of an arc wall | `2n` | 4 | `2n + 3` to `4n` |
| Widest wall | one sub-arc, ≤ 95.6° | the whole arc, to 360°, closed in u | as B |
| Arc rim's image (`Pcurve::IsoArc`) | map unchanged; certificate must take a row that is the arc times a polynomial | map unchanged; certificate must take the quartic and other sections' breaks | as B, with the polynomial |
| Sub-arc walls, joint struts, joint pins, `SubArc` names | kept | deleted | deleted |
| Interpolation lanes in `skin` | one | two | one |

Feasibility, each with the smallest probe that settles it:

- **Do the readers bear a high u-degree?** (mine and the combination; unsure.) Probe: take a loft that finishes today with arc walls (concentric circles, three sections, v-degree 2), raise its walls' u-degree to 6 and to 12 with the knot algebra's existing degree raise, a change that moves no point, and run the same finish. What it reads: whether tier 3, the seam certificates, mesh and mass properties still pass, and at which ε. The rim image will refuse the raised row; exclude it by raising after the rims are stated, or count it as known.
- **Do the readers bear a wall that turns up to 360° and closes on itself?** (B's and the combination; B marks it unsure.) Probe: the same concentric-circle loft with its walls written as B's quartic and no cut, since its weights are common and the body is unchanged. Lofted circles were one wall until 2026-11-23, so the probe reads what has been written since.
- **Does the rim certificate extend?** Not a probe but the first unit of either build; both answers owe it, and B's sketch (build the circle's net in the row's spline space and compare control points) serves the combination if the polynomial factor is applied to that net too.
- **Is the dependence under B's form visible?** Probe, in a model and needing no kernel: one rational spline section in a three-section loft, its weights scaled by 2, the two walls compared between sections. I have the arc case (my `exp.py`); the result for a general section is algebra.

Order: run the two kernel probes before the question goes to Ev, since each can remove an answer. If the degree probe fails at 12 but passes at 6, the combination holds for lofts of up to three differing arcs and needs a stated bound; that is a different question from the design and should be put separately.

## What I would put to Ev

Two questions, independent, each answerable in a word:
1. *May a lofted arc be one wall, however wide, by writing it with no C⁰ knot?* (B's question; I now recommend yes.)
2. *Is a loft's wall the interpolation of corresponding points, so that the body cannot depend on the weights a section was written with, at the price of a wall whose degree grows with the number of sections that differ?* (Mine; I hold yes.) On no, B's quartic is the form to build, and the README should then say that a loft's body between sections follows the kernel's weights, with a rule for sections that bring their own.

Not checked this round: any kernel code beyond what my first report read; B's 80° reading on 300°/200°/340°, which my asymmetric model also gives (80.6°) against the census's 8.41°, so the two models agree with each other and not with the kernel there.
