# Designer A on the closing table: which walls are exact, which are a certified fit

**My position does not change (likely). The table removes one reason I gave and leaves the rule standing on the others.**

## The rule

**Principle.** A loft's wall is its sections' points interpolated along the loft, and the wall stores that. The surface the readers work on is derived from it, and it is the exact one wherever the sections, as they are written, already are that surface. Where they are not, nothing exact is manufactured to stand in: the derived surface is a fit, certified within ε.

**Today's means.** "The sections already are that surface" is decided on structure, with no count and no degree:
- every wall of a loft at v-degree 1, and of every two-section loft (the stored net is the same point set);
- every wall whose sections carry one weight function: straight sides, one outline placed at several stations, arcs of one angle at any radius. Equality is read on the weights' bits, as `skin` reads its lanes today.

Every other wall is the fit: a polynomial spline around the section, degree 7 as measured, exact along its struts. Two differing angles are a fit, as seventeen are.
## Does the table change it?

In round 3 I named, as the first thing that would overturn me, the fit not beating the exact wall at three and five angles. With the readers' waste removed it does not beat it at three (8.3 s against 6.2 for the Boolean) and ties at five. So speed at small counts is no longer a reason for the fit, and I withdraw it. I hold the rule on these:

- **Taken with the mass that follows, the two are level at three and the fit leads at five.** Boolean plus mass: 9.6 s exact against 10.1 fit at three angles; 48 against 37 at five. The table's spread is a third, so the exact wall's lead at three is inside it.
- **The exact wall's times lean on the one saving that is not proved.** Of the four switches, the uniform weight is the one that changes bounds, and it applies to the exact wall (its weight does not vary along the loft) and not to the fit (its weight is 1). If that saving does not stand, the exact column worsens and the fit's does not.
- **The fit's answers are tighter.** At five angles its volume is ±1.3e-5 against the exact wall's ±1.1e-3.
- **The exact wall has an end.** Nothing reads it at seventeen angles, and it does not finish from degree 25. So any rule with an exact arm for differing angles needs a second boundary somewhere between two and twelve, a number chosen for speed.
- **Where the exact wall is free, the table says keep it, firmly.** At one angle the fit costs 14.4 s against 4.4. That is the boundary my rule already has, and it is a fact about the sections.

## What the rule makes true

- One boundary, and it has a meaning: the sections share a writing or they do not.
- Adding a section never changes the kind of a wall unless it is the first to differ. No loft is out of reach for its count of sections; cost follows the widest arc and ε.

## What the other coherent rules lose

- **Exact up to some count, fit beyond** (exact always is out: seventeen angles do not read). It gains at most a quarter of a Boolean's time at three angles and nothing at five. It loses the single boundary: the same wall is a rational surface with closed-form rims at three sections and a polynomial fit with certified rims at six, and the count between them is tuned to today's readers. When a reader changes speed, the right count moves and bodies change kind.
- **Fit always, equal angles included.** One kind for every arc wall and no boundary. It loses three times over on the commonest loft, circle to circle, and writes an approximation to STEP where an exact low-degree surface exists. It is the only rival I find coherent, and it loses on the table.

## A loft whose angles become equal as a parameter moves

At the value where the last differing angle meets the others, the wall changes from the fit to the exact net.
- *Unchanged:* the body, beyond the fit's certified bound (under ε); the faces, their count and names; the struts, which are the same exact rows in both.
- *Changed:* the kind of the wall's surface, its cap rims from certified to closed-form, its speed, the width of its measured volume.
- I accept that, because no point moves and nothing an author picks or names changes. It is the same event as two fillets meant as 90° differing in the last bit: equal in intent, unequal by rounding, so the fit, slower and correct.
- Under a count rule the same change of kind happens at whichever coincidence crosses the threshold, and the exact wall's degree also steps by two at every other coincidence. Under my rule there is one such value, where all agree.
- At an enclosure scalar, a box of parameters that straddles the equality cannot take the exact net, since one member alone has it; the fit holds for every member. So the fit is also the answer wherever equality is not decided for every value a section stands for. Read, not run.

## What Ev should see beside it

The lily leaf builds today, on the surface that depends on the weights, in 56 s. Under the points it is the fit, at 169 s. That is the principle's price on the one real part in the table, and no choice between exact and fit avoids it.

## Confidence

- Exact where the sections share a writing, fit elsewhere, no count: likely. The behaviour at an enclosure scalar: unsure.
- That a count buys nothing worth a second boundary: likely. It rests on timings with a third of spread; a quieter run at two and three angles, with the uniform-weight saving proved, could show more than I credit.
