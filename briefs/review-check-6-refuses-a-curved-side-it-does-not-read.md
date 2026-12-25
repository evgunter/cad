# Review: check 6 refuses a cylinder, cone or sphere face whose side it does not read

Common brief: `briefs/reviewer-common.md`. Row: `work/scalar/check-6-passes-an-analytic-curved-face-whose-side-it-does-not-read.md` (P1). Implementer brief: `briefs/check-6-refuses-a-curved-side-it-does-not-read.md`. Size M/L, a single full review: a verdict turns from *passed in silence* to *refused*, and a new reader decides it.

It is stacked on PR 11092 (a torus is counted and not read face by face; its review is `briefs/reports/review-pr-11092.md`). **What is PR 11092's is not yours**: `torus_cover.rs`, the census, `a_torus_is_claimed_once.rs`. The message that starts you gives the base to diff against.

What is ratified: DESIGN `[topology.tiers]` (check 6, "holds each curved face's sense bit"), `[topology.operators]` ("Which way a loop turns"), `[failure]`; `crates/topo/README.md`, the tiers.

## What it does

The readers of an analytic curved face's side, in order: the closed form (with its seam region's); the rotational lane; and new, the reader that spline faces have, at a point clear of every edge (`spline_trim::chart_side`), made general over a chart (`side::{Chart, Stretch}`; `side/revolved.rs` for the four surfaces of revolution). A face that none of them reads refuses (`CurvedSideUnread`, which was `SplineSideUnread`), unless `NoSide` names why its loops encode none.

The lane's own counts, not repeated by you: over 8,070 face states of the fast sets of four crates no sound face refuses as unread, and the point reader agrees with the closed form or the lane on all 5,700 distinct cylinder and cone faces that those read.

## Claims to falsify

1. **The reader never says yes to both bits.** This is what a silent wrong answer would be. Turning the bit moves the turn at one pole by +2π and at the other by -2π, so where the loops pass both poles the chain closes under either bit. The lane found that the reader then agreed with both, for a lune with a hole and for a ball less a cap at each pole joined by a meridian, and changed three things: `NoSide::BothPoles` holds for one loop that passes each pole once; where the loops together pass both singular points, exactly one loop is an outline (or two are the rims of a strip) and every other a hole, else `NoOneRegion`; one loop alone that passes a pole more than once refuses as unread. Try what gets past them:
   - several holes, a hole that touches a pole or the outline, a hole in band of having no width;
   - a loop whose vertex at a pole is in band of it, on either side of the band;
   - two loops that each pass one pole; two that both pass the same one;
   - two loops that *each* pass both poles (a lune with a lune taken out of it): `one_outline` counts one outline and one hole there. What is the face then, one piece or two that meet at the poles, and what do the two bits say?
   - the hole's loop alone reversed;
   - the same on a spindle sheet's two apexes, on a horn's one cusp, and on a cone's apex.
   For each: both bits, what check 6 says, what the whole of tier 3 says. Ask the reader directly as well, since the closed form and the seam region answer before it on most of these.
2. **`NoSide` names only faces whose loops encode none**, each read by what its comment says. `Whole` at a sphere whose only loops bound no area; `ClosedBothWays`. Turn the bit of one of each and see who refuses.
3. **The charts.** The cylinder's and the cone's domain is open along the axis (`f64::INFINITY` in a `Rect`): does any arithmetic of the search or of the ray make a NaN or an endless box of it? The hull over a box (`Revolved::hull`): check the bound by hand on each surface, a cone across its apex and a spindle sheet included. The period and the seam: a loop that starts on it, one that winds twice, a ring that winds as the wall's two rims do.
4. **The image's box.** `Drawn::bbox` takes `Pcurve::chart_box` and adds the two ends. Is `chart_box` outward for every image form there is (a harmonic, a projection, an iso line, a fit beside its deck element)? A box that is short by a rounding turns a crossing count. 52 halvings: what does a stretch say whose box never clears?
5. **What refuses newly is not sound.** The lane's count says so for the suites. Go past them: random sections of a cylinder, a cone and a sphere by planes near a tangency, faces 2 to 50 ε wide, long thin ones (1e4 by 1e-6), a radius of 1e3 and of 1e-4, all three ε. For each that refuses, say whether the body is sound.
6. **The silence beside check 8.** An `Unlifted` or `Chain` cause gives way where the pcurve pass has a finding on that face (`PcurveMintError::on_face`). Is a face ever left with neither? Does a finding of check 8 that has nothing to do with the side hide one that matters to a caller? What do the passes say that stop before check 8?
7. **The chart-singularity arm's input** has changed (`flattened` is filled whether or not the side is read). Does any body pass or refuse there that did not?
8. **Check 7** (`plus_v_errors`' negative volume): the row says whether anything still reaches it. Is it so?
9. **At `Interval`, `Dual` and `Sym`.** The reader is made on the value view. A sound body that passes at `f64` and refuses at `Interval` is a finding, and the lane has just mended a panic there.
10. **Who swallows it.** The finding's name and words have changed: the readers of `SplineSideUnread` in the façade, the binding, the viewer, the step-import refusal words and the escalation roster.

## Style lane

As the common brief. Besides: does the generic reader read as one thing, or as the spline's with a second chart let in? Names left over (`spline_trim` holds a sphere's chart now): say whether a rename or a move is worth a follow-up. The comment block over the curved arm of check 6 states the order of readers: is it true and is it all needed?

## Running things

As the common brief. The lane's suites are not to be repeated. Mutants on the three `NoSide` arms, the order of the readers, each surface's domain, the sign of `reversed`, the seam's shift, and the rule beside check 8.
