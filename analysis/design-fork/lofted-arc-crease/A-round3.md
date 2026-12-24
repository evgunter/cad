# Round 3, designer A: what is stored for a loft's wall

**Recommendation (likely on the first sentence, unsure on the second until the probe): the wall stores what it is — its sections and the interpolation along the loft — and the surface the readers work on is derived from that. Where the sections differ in arc angle, derive a plain polynomial spline fitted around the section, certified to lie within a fraction of ε of the wall; everywhere else keep today's exact net.** The degree-`2n + 1` surface of rounds 1 and 2 is then never formed, its degree limit never met, and the cost no longer grows with the number of sections.

To Ev's question as asked: no precision brings "weights in the average" closer, since it is a different surface (about 1% of the section spacing away). But a low-degree surface can be brought within any ε of the *right* one, and more cheaply than the question supposes, because only one direction needs fitting.

## 1. What is stored, what readers read, what the author sees

The wall is `S(u, v) = Σ L_k(v)·P_k(u)`: `P_k(u)` section `k`'s point around the section, `L_k(v)` the interpolating functions along the loft. Two facts shape every option:
- **Along the loft the wall is already a low-degree polynomial spline, exactly.** All the cost is around the section, where each `P_k` is a rational curve of degree 2 with its own denominator.
- **Each `P_k` alone is cheap and exact.** The expense comes only from writing all of them over one denominator so that one NURBS holds the wall.

The options, as final states:

**(a) Store the exact NURBS, degree `2n + 1`** (rounds 1 and 2). Exact, one kind, nothing certified because nothing is approximate. Cost grows with every differing section, in every reader, and has a ceiling.

**(b) Store the description and a fit: the approximating kind, `Surface::Approx`.** That kind exists for offsets (DESIGN `[surfaces]`: "a fitted net carrying the intensional description of what it approximates"; the bound sits on the face's slot). Its description gains a second case beside `Offset`: a skin, holding the section curves and the loft's parameters. The fit is built *per section*: each `P_k(u)` is replaced by a polynomial spline `P̃_k(u)` on shared knots, and the fit is `Σ L_k(v)·P̃_k(u)`, an ordinary non-rational spline surface.
- *Certified:* `|P_k − P̃_k|` on each span is a bound on a quotient of degree `d + 2` (fit degree `d`), per section; the wall's bound is those times the sum of `|L_k|`. It is small arithmetic, at `Interval`, with no search. Far simpler than an offset's certificate.
- *Struts (the edges a profile vertex sweeps) stay exact.* Make each `P̃_k` match `P_k` in position and first derivative at the wall's two sides. Then the fit's side column is `Σ L_k·vertex_k`, the same polynomial row the neighbouring wall holds bit for bit, as today; and the fit's tangent plane along the strut is the true wall's. So a strut where two walls meet smoothly stays smooth, and nothing new can read as a mixed dihedral there.
- *Cap rims become certified, not closed-form.* The cap's edge is the section's true arc. The wall's own row there is `P̃_0`, in the cap's plane and within the bound of the arc. That is `[edges]` as written: the description is the locus, and every representation is a cache with a certified residual. What is lost is `IsoArc`'s closed form for this rim; what replaces it is a straight chart line plus the face's bound. So the fit must sit well inside ε (I model ε/4), or rim residuals land in the band where decisions refuse.
- *Tier 3* reads it as it reads an offset face: the face is what its description says, within its certificate.
- *STEP* writes the fit: a non-rational spline of degree 5 to 7, which every system reads. Option (a) would write a rational surface of degree 7 to 21, which many do not. Read back, either is a spline face with no memory of the loft, as an offset is today.
- *Offset and shell:* an offset's description holds a NURBS base, so an offset of this wall would be certified against the fit, and the two bounds add. The clean state is that an offset's base may be a described surface, with one budget split between them. That is owed under (b) and I have not sized it.
- *The author and a later edit* see one wall per arc, the same names, and the same body to within ε. The pieces are knots inside a face and never faces. The fit is recomputed from the recipe, as an offset's is; it is linear in the sections' points at fixed parameters, so it carries a document's variables and needs no iteration.

**(c) Store the description, keep the wall exact, and have readers bound it section by section.** A reader that needs a bound on `S` or its derivatives over a cell takes each `P_k`'s bound (degree 2) and combines them with the `L_k`. The result is looser than the single quotient by at most the sum of `|L_k|` (1.3 to 2), and costs time linear in the number of sections. Nothing is approximate. But each bound door needs a new arm (I count three: `patch_bound`, the measure quotients, the mesher's chords), marching and STEP still need an evaluator or the high-degree net, and it is in effect a new surface kind in a closed enum.

(b) and (c) store the same thing and differ in what is derived. That is why I am sure of "store the description" and not yet of which derivation.

**Where exact is free, stay exact.** No fit, no new kind, where today's net already writes the wall:
- every loft at v-degree 1 and every two-section loft. The homogeneous net puts each point on the same chord between corresponding points as the point skin does, so it is the same surface; only its parameter along the loft differs;
- every wall whose sections share one weight function: lines, station sweeps, and arcs of equal angle at any radius. One wall per arc costs these one degree at most.

## 2. Pieces for a fit within ε

Model (`d2b/fit.py`): arcs of radius 1, each `P_k` interpolated piecewise at Chebyshev points, pieces counted around the whole arc, target ε/4 after a factor 2 for the interpolation along the loft. A real fit with smooth joins would need a few more control points and no more pieces.

| Sections' arc angles | exact degree | fit degree | ε = 1e-6 | 1e-9 | 1e-12 |
|---|---|---|---|---|---|
| 60°, 170°, 110° | 7 | 5 | 8 | 26 | 76 |
| | | 7 | 4 | 10 | 22 |
| | | 9 | 4 | 6 | 10 |
| 90°, 200°, 120° | 7 | 5 | 10 | 30 | 90 |
| | | 7 | 6 | 12 | 24 |
| | | 9 | 4 | 6 | 12 |
| five, 40° to 220° | 11 | 5 | 12 | 34 | 100 |
| | | 7 | 6 | 12 | 28 |
| | | 9 | 4 | 6 | 12 |
| ten, 30° to 300° | 21 | 5 | 18 | 46 | 138 |
| | | 7 | 10 | 18 | 36 |
| | | 9 | 6 | 10 | 20 |

- **Cubic is out**: 192 to 338 pieces at 1e-9 and over a thousand at 1e-12.
- **The count follows the widest arc and ε, barely the number of sections.** Ten differing sections need about twice the pieces of three, where the exact degree goes from 7 to 21. Each factor of 1000 in ε costs about 2.3 times the pieces at degree 7.
- **Shared edges and rims.** Struts: exact, by the matching at the sides above. Cap rims: within the bound, in the cap's plane. The joints between an arc's own pieces need knots where a section's parametrization is only once differentiable; they stay inside the one wall, smooth by their knots, so the rule from PR 5913 asks for no cut.
- Not modelled: the fit at `Interval`, and whether the mesher and the Boolean's marching are sensitive to 10 to 36 spans.

## 3. If the exact surface is kept, whose cost is it?

By reading, not timing:
- The readers' bounds form quotients over powers of the weight: the third power for second derivatives (`patch_bound`, the mesher's chords), the fifth for the measure (`derivative.rs`, "The measure quotients"). A Bernstein product of degrees `a` and `b` costs `a·b` per direction, and these are products of degrees like `2p` and `3p`. From u-degree 2 to 11 that is about 30 times per product. They use each direction's own degree, so the v-degree of 2 is not inflated; I withdraw that suspicion from round 2.
- The trial measured 5 and 10 times, well under 30. So either cells are fewer at high degree or much of a Boolean's time is elsewhere (marching, point evaluation, pcurve certification), which grows more gently. I cannot apportion it by reading, and the probe will.
- **What belongs to the exact surface itself:** point and derivative evaluation, which is quadratic in degree for one net and linear in sections if read section by section; and the number of control points. **What belongs to forming one quotient:** the 30. Under (c) the second goes entirely. Under (b) both go, and what is paid instead is spans.
- A polynomial fit has weight 1, so its bounds are plain polynomial hulls with no weight powers at all. Its integrands are still products of the surface with its derivatives (degree about `3d`), so per span it is not free. Whether 10 spans of that beat 2 spans of degree 7 rational is the measurement.

## 4. How common is the slow case?

It needs all of: v-degree 2 or more; three or more sections; corresponding arcs whose *angle* differs from section to section. Radius does not count, since an arc's weights depend on its angle alone.

Not in it: circle to circle; a rounded rectangle to a rounded rectangle (every corner 90°); any taper or scale of one outline; a station sweep; anything all straight; any two-section loft. In it: an outline whose corners open or close along the loft (a rectangle becoming a trapezoid with rounded corners), a D-shape whose flat grows, a bulged side whose bulge changes. I judge that a minority of lofts and not a rare one (unsure; a census of the demos' and tests' lofts would say).

One thing makes it more common than it looks under option (a): **"the same angle" is decided on bits.** Two fillets both meant as 90° but computed by different routes can differ in the last place, and then count as two weight functions. Under (a) that silently raises the degree. Under (b) it changes which writing is stored and nothing an author can measure. Under neither does it move the body beyond ε.

## 5. Recommendation, confidence, what would overturn it

**Store the description; fit at degree 7 where the sections' weights differ; exact elsewhere.**
- The wall stores its sections: likely. It is what makes the wall's meaning independent of any writing, which is the principle Ev accepted in spirit, and both (b) and (c) need it.
- The derived surface is a fit, (b), rather than section-wise readers, (c): unsure, leaning (b). It reuses a kind, a certificate slot and a Boolean path that exist; its cost does not grow with sections; it has no ceiling; and it is the only option that makes STEP output ordinary.
- Against (a): it is the only option whose cost Ev has already seen and disliked, and it has the bit-equality trap above.

What would overturn it, each a measurement in the kernel:
1. **The fitted body's Boolean is not faster than the exact one at three and five angles**, at ε = 1e-9 with 10 to 12 spans of degree 7. Then spans cost more than I expect, and (c) or (a) stands for small `n` — though (a) still cannot be the answer at ten sections.
2. **Most of the 5 and 10 times is in forming the quotients.** Then (c) is cheap to reach and keeps exactness, and I would move to it.
3. **An approximating face refuses where a spline face passes**: at a cap rim that is no longer closed-form, in the embedding certificate, in a Boolean arm, or at a scalar with no fitting lane (`ApproxLaneUnsupported`). The probe should run 60°/170°/110° as a fit through finish, embedding, mass, mesh and the same rim-cutting Boolean at all three ε.
4. **Rim residuals at ε/4 still land in the refusal band.** Then the fit needs a tighter share, and the piece counts above rise by the table's rate.

For Ev, one question: *may a loft's wall, where its sections' arcs differ in angle, be stored as its sections plus a polynomial surface certified within ε of it, as an offset face is?* On yes: no degree growth, no limit on sections, cap rims certified instead of closed-form. On no: the exact surface with readers that bound it section by section, which is more work and keeps every edge exact.

Not checked: how far `Surface::Approx` is carried by Booleans today beyond the README's "met through its fit"; the offset-of-a-fit budget; any timing. I ran no cargo; the table is a numpy model.
