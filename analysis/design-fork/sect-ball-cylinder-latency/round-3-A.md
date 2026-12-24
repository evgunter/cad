# Round 3, designer A: I hold. Compact fit, no kind for the class, the formula in the edge's description. `likely`, firmer than round 2
**My speed trigger was met on the letter.** I said I would move if everyday poses stayed past about 0.5 s; pipes (0.57–0.71), ball ∪ torus (0.63) and the tilted torus (1.25) do. I profiled two of those poses on the fit branch, to see whether the *curve* or something else is slow. It is mostly something else, and that is why I do not move.

## What decided it
**1. What is left is not the price of a spline.** My runs, whole process, 10⁹ instructions, my own poses:

| | total | not owed by the representation |
|---|---|---|
| pipes, radii 0.5 and 0.3 | 7.2 (0.48 s) | 1.6 proving by search which branch it is, which the formula at the intersection knows; up to 1.0 in 172 contact readings, many of them repeats (B counted 44 for 4 arcs on ball ∪ rod) |
| torus and block tilted 0.05 | 11.4 (1.04 s) | **5.1 in two calls of `planar_run_winding`**, which want only the *sign* of a planar loop's turn and get it from an exact interval area integral over every span, 8 times; 1.1 in the branch search; up to 1.3 in 154 contact readings |

By subtraction both come to about 4–5, inside B's mark of 5. That is arithmetic, not a measurement. The 5.1 is a defect in one reader; making it cheap serves every spline-edged face, which a kind would not.
**2. A fitted section has a meaning over a wide box, which C said would move them.** Where the curve has a formula, a fit's control points are a *fixed linear map* of the formula's values at fixed angles. Choose the angles and knots once at `f64`, and evaluate the formula there at the lane's scalar. Each member of the box then gets its own spline. C6 already splits it so: structure chosen at `f64`, values the scalar's. I tried it outside the kernel: one quintic structure of 48 spans, ball ∪ rod's radius and offset each varied by ±10 %. Every member tried was within 1.1e-10 of both surfaces. A dual gets its derivative by the same map. Two limits: I ran members at `f64`, not an enclosure, where the map can widen a box by up to 7.5 times without `Sym`'s correlation; and the lane is not built. By the box check no curved pose builds past ε today either way. So the formula is needed at every scalar **once, at the intersection**, and no reader of the edge needs it.

## The rule: what earns a curve a kind
**A curve is a kind of its own when someone states it or asks about it by its own data (a radius, an axis, a pitch), so that a spline within ε would lose an answer and not only time.** To apply it, name the question and who asks it. If the only thing lost is speed, the slow reader is what to fix.

| curve | the question | a kind? |
|---|---|---|
| line, circle | direction, centre, radius, coaxial with what; drawn and dimensioned | yes |
| ellipse | centre and axes; drawn in sketches, and sweeps to a spheroid or an elliptic cylinder | yes |
| hyperbola, parabola | none is asked today, and a spline holds them exactly | no |
| `Spiric`, and the square-root class | none: they only arise where two surfaces meet, which the description already says | no |
| a helix (not in the list asked) | pitch and radius, stated by the author of a thread | yes, when threads come |

- **PR 5652** agrees: Ev kept circles and ellipses, and doubted kinds that gain only speed or stability.
- **PR 1858** does not, and Ev should be told so. It chose `Spiric` when the fitted route was blocked for every torus. That block is gone. `Spiric` stays until the fit serves its poses acceptably (0.07 s today against 1.0–1.3 s tilted), and is then retired. Until then it is a named exception.

## The text I would change, `crates/geom-brep/README.md`
- **C1's heading and opening**: "**C1 — An edge's description says which curve it is, and its carrier is a curve held within ε of it.** Where the pair has a formula for the curve, the formula is read at the intersection, once, at the scalar in use. It names the curve and gives the fit its points."
- **C1's list of kinds, first sentence**: "**A curve is a kind of its own where it is stated or asked about by its own data**, so that a spline within ε would lose an answer: line, circle and ellipse. Every other curve is a spline, exact where one can be (a parabola or a hyperbola), and otherwise fitted. *Not yet*: `Spiric` is still a kind, until a fit serves its poses."
- **C1, new bullet**: "**A fitted curve is as small as its certificate allows.** Its spans come from its shape and ε, never from the steps of the search that found it."

## The strongest argument left against me
**The kind gives today what I promise.** `Spiric` runs at 0.07 s, while my case needs three reader fixes and a lane that nobody has built. If they land and pipes or the tilted torus still stand past the mark, with the profile spread over per-span work, then the spline itself is what is slow. The rule would then need B's second half ("or the fitted route cannot meet the mark"), and I would take one kind for the class. Second: this makes C1 stop asking for "the most exact form", which is agent-written but which Ev approved (PR 85).

## The one question for Ev
> **Should a curve have a kind of its own only where someone states it or asks about it by its own data, as with a circle's radius, and never for speed alone?** *Yes* (recommended): the edge of a hole drilled off-centre through a ball is a compact spline within ε, and `Spiric`, which you approved in PR 1858 when a fit was not possible there, retires once the fit serves its poses. *No*: one kind holds every such square-root curve exactly and replaces `Spiric`.
