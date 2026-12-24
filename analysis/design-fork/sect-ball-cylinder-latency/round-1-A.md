# Round 1, designer A

## Recommendation now: my answer moves

**Store these sections as compact fitted curves (B's answer), and add no curve kind now.** The kernel keeps the closed form in one place, the function that intersects the two surfaces, and uses it there to say which curve the edge is and to spare what proofs it can. In round 0 I put the exact kind first and the thinner fit second. I now put the fit first and leave the kind as a later, additive question. `likely` on the ranking, `sure` that the fit is right whichever way the kind goes.

## What moved me

1. **B's measurement.** I had called the thinner fit "the real rival" but had only a factor of two, from one constant. B has nine, end to end, with every certificate run: 27.1 → 2.9 × 10⁹ instructions, about 0.3 s. So the kind is no longer what makes the operation usable. What it still buys is about 0.3 → 0.1 s.
2. **My [one-way] argument was wrong.** I said the kernel holds this curve twice, as a formula and as a spline. But [edges] makes *every* stored curve a certified cache of the edge's description, circles included. A closed form that says which curve it is, with a compact cache beside it, is that design and no breach of it. The same passage, which C and I both quoted for the kind, is about the edge's *selector*. It does not ask for a curve kind.
3. **PR 5652, which I had not weighed.** Ev asked what is gained from "a zoo of rarely encountered closed-form curves" when NURBS must be made usable anyway, and approved the no-kinds answer with a doubt about special cases, not about dropping the kinds. The lasting reason is in the designers' reply: a closed form kept at the intersection is written once, and as a kind it is written again in every reader. That is a property of the final state, not a cost of getting there.
4. **`Spiric` shows that cost.** It still has no crossing with any face but a plane, no volume for some bands, and one oval regime unstated. A fitted edge has all three by the general route. My kind would have owed a crossing door against every face, quadrature on each face kind, and a recovery at import, for good.

## What PR 5652 does not settle

- *Rarity.* These sections are not rare: cross-drilled holes, pipe tees, a ball on a rod. Ev's objection is weaker here than for a hyperbola.
- *Exactness.* A hyperbola has an exact NURBS arc. This curve has none, so here "no kind" means an approximation within ε. That is what C2 already accepts for an edge, so it is no defect, but Ev should be told.
- *PR 1858* went the other way for one rarer curve. There the fitted route was blocked for every torus, and Ev's reason was that `Ellipse` already existed. In the same comment Ev wanted the fit wherever there is no special case. The two rulings agree if the line is "a kind only where the general route does not serve". This pair is then on the fit's side once the fit is compact.

## The others' main arguments

| argument | answered? |
|---|---|
| B: span count is the lever, and one number both spaces the search and sizes what is stored | Yes, and it is the better diagnosis. My constant was a symptom of it. |
| B: serves torus and spline sections, no reader changes | Yes. My kind could never do this, and I had left those pairs near 5 s. |
| B: aim at a tenth of ε, not at ε | Accepted. It corrects me: I raised the step constant until the certificate alone stopped it, which leaves later readers no margin. |
| C: the curve is known, so nothing about it should be found, fitted or measured | In part. *Which curve* is known, and need not be proved by search. *How far the cache is off* is measured for a circle too under PR 5652's rule. |
| C: cost should not depend on ε at all | Not fully answered. Quintic spans grow 2.2 times per factor 100 in ε. B's 0.56 s at 1e-11 makes that tolerable. |
| C: each later operation pays for the loops again (1.36 s) | Mostly. It shrinks with the spans (`likely`, not measured), and [operations.local] is the real cure under either answer. |
| C: a kind for the two-loop regime only | Loses to both. The curve's storage would change as a rod slides out of a ball. If a kind is ever built it should cover both regimes, by round 0's substitution. |

**What the kind still does better, and the fit does not answer:** drag-preview speed with full proofs; near-tangent poses (B's worst, 0.8 to 1.9 s); no carrier error; and a derivative by plain arithmetic at a dual number, where a fit's structure has to be agreed first. None is needed for "usable" today. If the first or second becomes a stated need, the kind can be added later without undoing anything.

## What the answers share, buildable either way

1. **The compact fit**: following the curve and storing it are separate; spans are chosen by measured miss, aimed at a tenth of ε, and degree 5 is today's means. Every pair with no closed form needs it whatever is decided here. (C lists the fit's order among its means for found curves.)
2. **The closed form used at the intersection.** C2 already says no tube is owed where the pair's closed form gives the crossing angle and the clearance. The edge door does this for ball × cylinder (`intersect::tube_bounds`), but the march still proves its tube by search. Not free: the carried section also reads its pads, reach and winding off the narrow tube (Ev's ruling, PR 7056), so those need a source first.
3. **The repeated contact readings** (44 for 4 distinct arcs, B), and **[operations.local]** for later operations.
4. **The target.** All three agree the row's 0.5 s was never argued. I now take B's form: a ceiling of about 0.5 s on one thread, stated in instructions, at every admitted ε, reported and never gating. Crossing cylinders (0.84 s) and ball ∪ torus (0.73 s) at 96 even spans do not meet it yet. Placing spans by miss is `likely` to close that and must be measured before Ev is promised it.

## The one question for Ev

> The curve where a ball meets a rod, or two unequal pipes meet, has an exact formula with a square root but no exact spline. **Do we store it as a compact fitted spline within ε, like every other found curve (about 0.3 s an operation, no new curve kind), or as an exact curve kind of its own (about 0.1 s, not built, and a method for it in every reader of curves)?** We recommend the spline now. The kind can be added later if dragging needs it.

On either answer the compact fit is built first, with C1 saying that a fitted curve's size comes from its shape and ε, and never from the search that found it.

## Not checked

I did not rerun B's probe, and I built nothing this round. B's figures cover closed loops only, spread evenly. The suite, open arcs, spline walls and the interval scalar are untested. If the compact fit fails there, my ranking for quadric pairs reopens.
