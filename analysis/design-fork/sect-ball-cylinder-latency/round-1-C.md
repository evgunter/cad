# Designer C, reconciliation round 1

## Recommendation now

**Both, in this order, and the order is the change in my answer.**
1. **A fitted curve is as small as its certificate allows**, chosen by the fit and not by the march's steps (B's rule). It
   is first, unconditional, and what the row's 0.5 s rests on. (`sure`: B measured it end to end.)
2. **The section of a ruled quadric with a quadric is still better stored as its closed form** (`likely`, down from the
   lead of my first report). It is no longer needed to make the operation usable. It is needed only if an ordinary quadric
   pair should cost what a circle costs and not depend on ε. That is a question about the target, and it is Ev's.

## What moved me

- **B's measurement.** I had the compact fit as an unmeasured lever worth "about a fifth of the spans". Built, it takes ball ∪
  rod from 27.1 to 2.9–3.6 × 10⁹ with every certificate kept. So the gap that a kind would close is about 5× (3 against the
  spiric's 0.4–0.8), and not the 66× I argued from. My first report's case rested on the larger figure.
- **PR 5652, in Ev's own words**: "we're going to have to make nurbs usable at some point, and so i don't know what we gain
  from having a zoo of rarely encountered closed-form curves", and of the faster kinds, "is it worth the complexity". I had not
  read it. It makes the per-reader arms of a kind a property of the final state that Ev weighs, and not a cost of the change.
  B's result is that sentence carried out: the fitted lane made usable serves every pair.
- **A's reparametrization** (`sin(φ/2) = κ sin ψ`) answers the one-loop regime that I left on the fitted lane.
## What did not move, and why

- **PR 5652's two facts do not hold here.** A parabola or hyperbola is exact as a rational quadratic, so nothing but speed was
  given up, and Ev took them to be rare. This curve has no rational form, so a spline of it is an approximation with a tube to
  prove, and it is common (a through-hole in a curved wall, a cross-drilled bore). B says the same of rarity.
- **PR 1858 is the nearer ruling**: a quartic with no rational form, where Ev said "given that the kernel already represents
  Ellipse as a special case, probably do that", and of a fit, "for the cases where it's not something we already have a special
  case for". That draws the line at whether a closed form is at hand. Here `ruling.rs` already computes it.
- **Held twice.** With the compact fit landed, the kernel still reads the closed form to count the loops, then fits and proves
  a stand-in for it. `[edges]` asks whether the curve is known in advance, and it is.
- **What 5× buys is not uniform.** B's own table has crossing cylinders at 0.84 s and the near-tangent rod at 0.8–1.9 s, past
  the mark, and cost still grows 2.2× per hundredfold in ε. A closed form covers the first and the third. (`likely`; not built.)

## The others' main arguments

| argument | answered? |
|---|---|
| B: span count is the cost, and a fit can be 20 times smaller | Yes, and accepted. A and I found the same cause and did not build it. |
| B: a kind does nothing for a torus or a spline | True, and no objection to having both. Neither A nor I proposed the kind alone. |
| B: a kind costs an arm in about 84 files, and Ev doubted a zoo | Partly. A's one kind that absorbs `Spiric` adds no kind to the count, which B has not weighed. The arms remain. |
| A: one kind for every "root of a quadratic along a ruling or parallel" | Not checked by me. The ruling half I had; the parallel half is A's algebra, unrun. If it holds it is better than my per-pair kind. |
| A: a `Spiric` edge is refused as an operand where a fitted edge is not | Not answered by anyone, and it cuts against kinds: a closed form lags in each reader until its arm is built. It must land with the kind. |
| Mine: a later operation pays 1.36 s again for curves it did not touch | Not weighed by either. The compact fit shrinks it by the same factor, and `[operations.local]` removes it. |

## What the two answers share, to build whichever way the rest goes

- **Following and storing are two things**: the fit picks its spans by measured miss, at degree 5 today, with the C1 sentence
  B wrote. This needs Ev only for that sentence and for "periodic cubic" becoming "periodic spline".
- **C1's rung 3 says what is true** ("the kernel has no kind for it"), and **the target is stated at every admitted ε, in
  instructions**, reported and not gating.
- **Every certificate stays, before the answer.** B's rule supersedes A's coarser march: the fit chooses the spans.
- **The bench rows**: one operation a kind pair, the near-tangent pose, a later untouched operation; timers print ε.

## The one question for Ev

**Once a fitted section is compact (ball ∪ rod at about 0.3 s, two crossing cylinders at about 0.8 s, growing 2.2× per
hundredfold in ε), should the everyday quadric pairs still be stored in closed form, as the spiric is, so that they cost what
a circle costs (under 0.1 s, at any ε)?** On yes: one kind for the class, absorbing `Spiric`, with its operand door,
quadrature and import in one program. On no: C1 says a closed form earns a kind only where a fit cannot meet the target.
