# Designer B on the closing table: which walls are exact, which are a fit

**Yes, my position changes.** Round 3 said a wall is a fit wherever the arcs' angles differ. I now say: **hold the wall exactly wherever the kernel can read the exact net, and as a certified fit only past that** (likely). The points decide the wall in both cases, and that is unchanged (sure).

**The reason.** I gave the fit two grounds: it reads faster, and the exact net is out of reach at 17 angles. The table removes the first. My overturn condition 1 was a fit slower than the exact wall at three angles, and it is (8.3 s against 6.2). My guess of 1 to 2 times today's time was also wrong: with the switches on, the fit is about 3 times today's on the lily and 6.5 times on circ2. Only the second ground stands, and it is about reach, not about differing angles.

## The rule

**Principle.** *A wall is the surface through its sections' corresponding points. The kernel holds that surface itself where it can, and approximates only where a limit of its own stops it. The fit then says what it approximates and by how much.*

- The choice is a function of the sections alone. It never reads ε, a timing or which operation comes next, so the same sections always give the same kind of wall.
- It is not a rule about speed. At five angles the rim cuts tie and the fit's mass is faster (6.1 s against 17). I would still hold that wall exactly.

**Today's means: a degree, not a count.** Exact up to u-degree 11, a fit above it.
- Degree is what the readers meet. A line among the arcs, a joint or an authored spline adds to it, and a count of angles misses that.
- 11 is the highest degree for which the table shows both a Boolean and a mass. Ten angles (degree 21) finished with a mass, but no Boolean is reported, and I read the edge certificate as stopping at degree 14 for a cubic loft. From 25 nothing finishes.
- The number is written down as the readers' limit. It may rise with them, and raising it moves a wall by at most the fit's bound.

## What the rule makes true
- Ordinary lofts carry no approximation: rims are the section's circle, STEP prints the wall itself, an offset has an exact base.
- No loft refuses for its number of angles, provided the fit's certificate holds there. The lily's leaf is built.
- Nothing jumps by more than the bound as a section is added or an angle changes.

## Angles that become equal as a parameter moves
- **Below the limit, nothing happens.** Take 60°/θ/110° with θ passing 110°: the net drops from degree 7 to 5 at that value. The wall is the same formula on both sides, exact throughout. Whether two angles count as equal decides only the size of the net.
- **Under my round 3 rule it did matter.** 100°/θ/100° would be a fit everywhere except at θ = 100°, so its STEP text, its rim and its cost would change at one isolated value.
- **What remains.** On a loft past the limit, the kind still changes where enough angles coincide. The wall moves by at most the bound and stays one wall. This is the price of having any limit.
- **A hazard under either rule.** The weight is `cos(Δ/2)` of a *computed* sweep (`crates/sweep/src/skin.rs`, `segment_curve`). A 17-station taper meant to have one angle could therefore count as 17 by rounding. Angles that differ only by rounding must count as one, through a named decision and not by comparing bits. I have not checked how often this happens.

## What the other coherent rules lose
| Rule | What it loses |
|---|---|
| Fit where angles differ (my round 3) | exactness at 2 to 5 angles for no gain in the rim cut; gives an equality of angles consequences |
| Always a fit | cylinder-like walls stop being exact, and circ2's cut goes from 4.4 to 14.4 s |
| Always exact, refuse beyond | the lily's leaf, which builds today |
| Whichever is faster | the kind would follow the machine and the operation; the crossing is near five angles, where runs vary by a third |
| Weights in the average (today's) | the principle: the wall follows how a curve is spelled |

The first is the strongest rival, since it needs no number. But "differing" is not a limit of the kernel, so it approximates where nothing requires it.

## What I would still settle
1. **The exact wall's volume at five angles is loose:** ±1.1e-3 on 19.05, against ±1.3e-5 for the fit. If that cannot be tightened, the limit belongs lower, at the degree where the mass still meets its target. This is the measurement most likely to move the number. It would not move the principle.
2. **The uniform-weight switch needs its proof before the exact times count.** I expect a short one (likely). With a weight `W(u)`, `S_u = (A_u·W − A·W_u)/W²` and `S_v = A_v/W`, and the module's convex-combination argument applies at the lower v-degree unchanged. It needs the weights along `v` to be *exactly* equal, tested on stored values. If it fails, the exact times are nearer "main as it is", but the rule stands, because it does not rest on speed.
3. **The lily's union is about 3 times today's** (169 s against 56, one noisy run). That is Ev's concern, in the one case where the fit has no exact rival. It should be stated on the PR.

**Confidence:** points decide the wall, sure. Exact where readable, likely. A degree and not a count, likely. The value 11, unsure, and only a means.

I ran nothing this round; the times are the table's.
