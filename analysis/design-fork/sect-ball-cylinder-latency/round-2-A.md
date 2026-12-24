# Round 2, designer A: I hold. The edge is a compact fitted curve; the formula belongs in its description

**No new curve kind. The edge's *description* says which curve it is, in closed form: these two surfaces, this sheet, this arc. Its *stored curve* is a compact fit within ε. `Spiric` then fails the same test and should go too, as its own later step.** `likely`; it is close, and the question underneath (below) could turn it.

## What decides it

**The formula's speed and its simplicity cannot be had together.** `carrier_net` already turns a line, circle, ellipse or spiric into an enclosing net of polynomial pieces, so that limb 2 reads every kind as it reads a spline. That leaves two ways to add the kind:
- *Readers see it through that net.* There is one method and no zoo, but readers again pay per piece, so most of the gain over a fit of some 50 pieces goes (`likely`, not measured).
- *Readers use the formula itself.* That is where `Spiric`'s 0.05 s comes from (`likely`), and each such reader is then a second method for a question the spline route must answer anyway, for tilted tori and lofts.

| reader | what the formula gives it that a spline cannot | today |
|---|---|---|
| Edge against a face | Nothing. Squaring out the root gives a trigonometric polynomial, a new solver for each face kind. | `curve_face` has splines built against plane, cylinder, cone, sphere, torus and spline faces. `Spiric`: plane only. |
| Area and volume | No closed value: the integrals are elliptic. Both are certified quadrature. | `props/spiric.rs` is 1,330 lines for the spiric alone |
| On both surfaces, and which branch | A proof by coefficients, no tube. But "which branch" is a fact about the two surfaces, so the description can give it to a fit too (C2). | the march still searches |
| A point's place on the curve | An angle and a sign, no search. A real gain, in time only. | iterative on a spline |
| STEP and import | A loss: export must fit a spline and import must recover the formula. | a fit is written as it is |

**Written once either way:** the formula, at the intersection. **Written per reader only with the kind:** the rest. `Spiric` is named at 223 non-test sites in 83 files. One class-wide kind makes each arm wider and removes none.

**What a user sees:** time (about 0.3 s against perhaps 0.1 s), and nothing else that I could find. The faces and edges are the same. The curve is aimed to within a tenth of ε (1e-10 m) and certified within ε. Nobody dimensions, names or selects such an edge by its formula, as they do a circle by its radius. That is what earns `Circle` and `Ellipse` their place, and it is the line I would draw.

## The strongest case against me

- **"The kernel holds the curve twice and keeps the copies in step by a tube and a count" (B, C).** True today, and the fix is the description: sheet and arc in place of a witness point ([edges]' *structural* selector). The stored curve is then a certified cache of it, as a circle's is. The kind also stores a copy, its coefficients, beside the two surfaces that determine them.
- **"PR 5652's curves had an exact spline and were rare; these are neither" (B, C).** Right, so that ruling does not decide this. [one-way] does: a new kind only where no existing one serves.
- **"PR 1858 chose a kind" (B, C).** The fitted route was then blocked for every torus. It now works: my tilted torus built, slowly. So that ruling's circumstances have changed, and Ev should be asked again, not quoted.
- **Slow poses.** Near tangency (0.8 to 1.9 s) and crossing cylinders (0.84 s) are unanswered until spans placed by miss are measured. This is the best argument on the other side.

## The question beneath this one

**What may a reader ask of a curve?** Today readers match on its kind, 675 sites for `Nurbs` and 491 for `Ellipse`, so any kind costs an arm in each. If a reader could ask only for a point, its derivatives, a foot, and an enclosure of a stretch to a stated width, a kind would be one implementation. The formula would then be the *better* answer: nothing to fit, no tube, no ε in the body. The regions of [one-way.readings] already work so: every bound is a method on the cover and "matches on no kind". The choice between formula and fit is hard only because this is not so for curves. I would file it as its own design question, and not hold the fit for it.

## What would change my mind

1. Readers of curves stop matching on kinds, as above: then I take the kind.
2. The compact fit, with spans placed by miss, leaves everyday poses past about 0.5 s; or full proofs while dragging become a stated need.
3. Derivatives: if a dual number cannot carry how such an edge moves with a dimension, and the formula can. I did not check this, and a user would see it.

## The question for Ev

> Where two surfaces meet in a curve that has a square-root formula but no exact spline (a hole drilled off-centre through a ball), **should the edge's stored curve be a compact spline within ε, with the formula kept in the edge's description to say which curve it is?** *Yes* (recommended): about 0.3 s, no new kind, and `Spiric` is retired once the compact fit is measured on its poses. *No*: one kind holds the formula and replaces `Spiric`, perhaps 0.1 s and flat in ε, with a method for it in every reader.

If the others hold the kind, put both to Ev as they stand: this is a judgement about complexity against speed, and no measurement we have settles it.
