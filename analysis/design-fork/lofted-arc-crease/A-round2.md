# Round 2, designer A

**Position (likely): I hold the converged form, at every number of sections, with no second form.** The wall interpolates corresponding points, and an arc is one wall. The probe found a limit in one reader, not in the design. Until that reader changes, a loft whose wall would pass the limit refuses at the loft's own door, by name. My confidence in "points" is unchanged; in "one wall" it rose; in "the readers bear it" it is now measured for five differing arcs and open beyond.

Terms as before. *Point skin*: the wall is `Σ L_k(v)·P_k(u)`, section `k`'s point `P_k(u)`. *Homogeneous skin*: today's blend with shares `w_k(u)`, the sections' weight functions. *Common weight*: the one denominator `Ω(u)` every section of a wall is brought to, so that a single NURBS can write the point skin. *The measure reader*: the volume and area quadrature in `geom-brep/src/props/quad/`.

## 1. Do I still hold it? What moved?

Yes. Three things moved, none of them the answer.

- **One wall is now the better form on evidence, not only on principle.** With the cuts kept (my first answer), the probe finishes 60°/170°/110° but the embedding certificate refuses the smooth seam (`Uncertified`, shared edge, `Departure`), and 300°/200°/340° did not finish in 90 s. One wall finishes and certifies at all three ε. Two high-degree walls meeting tangentially along a seam are a harder question than one wall with no seam. I withdraw "cut kept" even as a fallback.
- **The degree is `2n + 1`, B's figure, not my `2n + 3` to `4n`.** B's one linear factor per span is enough, because the points are already C¹ and only the common weight needs correcting.
- **The degree limit is 11, not 18.** So the reach is five differing arcs, not nine. That makes the limit ordinary to meet, and question 2 real.

What did not move: the reason for points. The probe adds to it. B's round 1 found that under the homogeneous skin a section whose end weights are not 1 gives two neighbouring walls two different strut curves, so the body opens. With rational spline segments landing, the homogeneous skin needs a rule that rewrites an author's curve before it can even close; the point skin needs none.

## 2. Six or more differing arcs

**It should build the same thing: the point skin. There should be no second form past some `n`.**

Why no second form. Suppose a loft of five differing arcs is the point skin and a sixth section switches it to the homogeneous quartic. Then:
- what the author sees is small for arcs (the two surfaces are 0.006 apart at matching parameters in the probe's P3, on a body of volume 10) and so would pass unnoticed, which is the worse case: the body's meaning changed and nothing says so;
- for a section with its own weights it is not small. Below six sections, rescaling that section's weights moves nothing. At six it moves the wall (B measured 0.24 on a chord of 2);
- every statement about the loft ("the wall does not depend on how a section's curve is spelled") would carry "up to five differing arcs".

That does not square with the principle that chose points, so I do not propose it. `[intrinsic.contingent]` is not a rule about small lofts.

What an author meets instead, until the reader changes: **a typed refusal at the loft, naming the count** ("this wall passes through six sections whose arcs differ; today the kernel measures at most five"), standing `Refusal::Unbuilt` with its tracker row (`[failure.taxonomy]`; the README's *Not yet*). Today the same loft finishes construction and then refuses at the volume with a message about a quotient's degree, which names the reader's arithmetic and not the author's loft.

The price, stated plainly because Ev should see it: **some lofts that build today would refuse.** Not the wide-arc ones, which crease and refuse today. The narrow ones: six or more sections whose corresponding arcs are each under 95.6° and differ in angle (a fillet whose angle changes along a loft). They have no sub-arc seam, so they build today, on the homogeneous skin. Under the point skin they need degree 12 and stop. I weigh that as a reason to fix the reader first, not as a reason for a second form: it is an order of work.

Two alternatives I looked at and reject:
- *Interpolate along the loft by a local scheme*, so each stretch reads at most four sections and the degree never passes 9. It changes what a loft is (a different surface through the same sections) and needs a cut at every section, for the sake of one reader.
- *The homogeneous quartic at every `n`* (B's fallback). Degree 4 always, and the fastest. It is coherent only with a rule that rewrites each authored rational section to end weights of 1 (a change of that section's parameter), and its shares between sections have no meaning an author could be told. It is the honest alternative for Ev; see question 5.

## 3. Is the ceiling the design's or a reader's?

**A reader's, and within that reader it comes from how a number is stored** (sure; read in both files).

- `pieces.rs`: `BINOMIAL_EXACT_MAX = 56` is "the largest `n` whose every binomial is an exact `f64`". `derivative.rs` sets `QUOTIENT_MAX_DEGREE` to it, and its "Degree ceiling" section gives the reason: every factor of a Bernstein product is then an exact integer.
- `cells.rs` (`MeasureCells::build`) refuses where `cell_measure_quotients` returns `None`, which it does when `5·max(p, q)` passes 56. The 5 is the reader's own means: it writes the flux integrand's second partials as one polynomial over the fifth power of the weight.
- Nothing about a degree-13 wall is ill-defined. P2 shows construction, tiers and embedding are not what stops.

So there are two layers of means between the design and the number 11: exact binomials, and a fifth power formed as one polynomial.

**The right state of the reader: it refuses where its bound does not certify, never at the size of a table.** The module already describes that other, honest stop ("the practical ceiling can sit lower on a wide weight spread… the reading is a refusal, not a bound"). Concretely, in order of reach:
1. *Past degree 56 a binomial is an enclosure, not a point.* `pieces::binomial` already forms the exact integer rounded once up to `n = 125`. At `Interval`, the certified lane, a factor one ulp wide is sound. That moves the stop from degree 11 to 25, twelve differing arcs. Whether the bounds still certify there, and at what cost, is to be measured; I expect wider pads.
2. *Do not form the fifth power as one polynomial.* The second partials can be bounded from lower-degree pieces at more subdivision. No stop at all; looser per cell.
3. *Read the wall as what it is.* On a point-skin wall the weight depends on `u` alone, and the wall is a sum of `n` curves of degree 2 times functions of `v`. A reader given that reads products of three low-degree quotients whatever `n` is. This is the form I would study if the times in P2 (mass 7 times slower at degree 11, Booleans 10 times) prove to be the real limit; it asks whether the wall's stored description should be its sections and the single NURBS a derived writing. That is a larger question and not this fork's.

One thing I could not settle by reading: whether the reader raises both directions to `max(p, q)` before multiplying. If it does, a wall of u-degree 11 and v-degree 2 is read as 11 by 11, and part of P2's slowdown is the reader's own. Worth one look by whoever owns it.

The same constant also gates `mesh/chords.rs` (at `3p`, degree 18) and `patch_bound.rs`; the measure reader is the first to bite.

## 4. A straight segment that corresponds to an arc

**Both are partly right, and round 1 (mine included) was loose.** A line has weight 1, so it adds no factor to the common weight: B is right that it adds nothing to the count of weight functions. But the degree is set by the section that is multiplied by the most. An arc section is its own quadratic times the *other* arcs' weights: `2 + 2(a − 1) = 2a` for `a` differing arcs. A line section has no weight of its own to leave out, so it is its degree-1 curve times *all* `a` weights: `1 + 2a`. So the probe is right that the degree rises: by one, not by two.

The rule, for any mix: **wall degree = the largest, over sections, of (that section's own numerator degree + the degrees of all the other distinct weight functions), plus one where the wall has an interior joint.** Arcs only: `2a` (+1). A line among `a` arcs: `2a + 1` (+1). A polynomial spline of degree `d`: `d + 2a` (+1). Under today's limit of 11: five differing arcs alone; five narrow arcs and a line; four wide arcs and a line. Algebra, not run.

## 5. What I would put to Ev

1. **Is a loft's wall the interpolation of corresponding points, at every number of sections?** *Yes*: build it; the wall's degree around the section grows by two for each section whose arc differs; the measure reader is changed first so that its limit is not what an author meets, and until it reaches a given loft that loft refuses by name. *No*: build B's quartic on the homogeneous skin, degree 4 always, with authored rational sections rewritten to end weights of 1, and say in the README that the surface between sections follows the weights. Confidence in yes: likely. What would lower it: finding in step 1 of question 3 that the bounds do not certify past degree 11 at any reasonable cost, which is the next thing to measure.
2. **May a lofted arc be one wall, however wide?** *Yes* (both designers; likely, firmer after the probe). Ev should see two consequences with it. A Boolean whose hole lies wholly inside a spline wall refuses today (`RingOnCurvedFace`), and one wall meets that more often: the 340° and pinned bodies pass today only because the hole straddles a cut. And the split-rim mesh rule, written for the creases this removes, has to go with them.

Not a question for Ev: the order of work (reader, then skin); the rim certificate's new check; the degree rule in question 4.

## Not settled

- The pinned full circle after a cap-rim cut reads volume 1.088 ± 20.7 where today's form reads 1.459296 (P1, note e), cause unknown. It is specific to the wide wall and should be understood before question 2 is called closed.
- A full-turn wall over several stretches along the loft, and Booleans on 300°/200°/340°, were not run.
- I ran nothing this round; the reader claims are from reading the three files named, the degree rule is algebra.
