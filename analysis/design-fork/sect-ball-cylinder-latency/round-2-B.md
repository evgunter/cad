# Round 2, designer B
## Answer: I move back. Store these sections as compact fitted curves, and add no kind. `likely`
`Spiric` stays only until the fit serves its poses at the mark, and is then retired. I have now crossed twice, so here is why. Round 1 named what would move me back: "if those readers need to know which pair a curve came from, the kind is a zoo under one name". I then read the readers. They do.

## What decides it: the formula stops at the point evaluator
A circle or an ellipse gives its readers *answers*: roots, areas, exact images, a file entity. One square root over an angle gives a point and a foot. Its area is an elliptic integral, its crossings need certified root isolation, and STEP has no entity for it. Each reader is back to certified numerics, which the spline already has.

| Reader | Compact spline | The formula |
|---|---|---|
| Crossing another face | built for every analytic face (`Door::SplineComposite`) | `Spiric`: planes only, by a door of its own (1,079 lines). A class kind owes one general method. |
| Area and volume | exact rule per span, or the general projected lane | certified quadrature with an integrand per face kind (`props/spiric.rs`, 1,330 lines) |
| Image on each face | projected, one lane, a certified bound | exact, but one form per home surface (`SpiricImage::Cap`, `::Wall`) |
| Edge certificate | on-surface bound and tube, per span | **gains**: both true by construction |
| Foot of a point | iterative, about 14,000 a boolean | **gains**: read off |
| STEP | writes itself | writes a fitted spline; import must recover the formula |

**The dilemma.** Readers could take the formula through one general door (a jet and an enclosing net, as `carrier_net` already does for limb 2). Then it is written once, but they pay per piece of the net, much as they pay per span of a compact fit. Or each reader gets its own arm: fast, and written again each time. The 0.1 s and "written once" are not both on offer. I could not price the first form (`unsure`); it is the strongest version of the other answer.

**The record agrees.** 57 tracker rows have "spiric" in their name and 34 are open, 31 of those not about splines too. One (closed) was a torus wall refused because a `Spiric` edge stood beside a fitted one: two representations of found curves also have to be made to mix. Spline rows are more numerous, but they are owed either way.

My round-1 "held twice" argument falls to A's reply: `[edges]` makes every stored curve a certified cache of the edge's description, so a formula that names the curve beside a compact cache is the design.

## What a user would see (measured this round)
A torus united with a block, four ovals, then the block tilted slightly:

| Pose | Curve | Seconds |
|---|---|---|
| parallel to the axis | `Spiric` | 0.07 |
| tilted by 0.05, 0.005 or 0.0001 rad | today's fit | 6.8–7.5 |
| the same three tilts | quintic, 96 even spans | 1.2–1.4 (∖: 1.7–1.9) |

- Same faces and edges in every pose. The two fits' volumes agree to about 1e-10 m³. **A user sees time and nothing else**, plus a hundredfold jump today when a block leaves parallel.
- **This is the best evidence against me.** The fit misses the 0.5 s mark here by about three times, so retiring `Spiric` today would be a regression. Known levers, none measured: spans placed by miss; no tube where the pair's closed form has classified the section (C2); each reading taken once. The probe also printed eight fits for four ovals, so each may be fitted twice (`unsure`; worth checking in the build now under way).

## The question beneath: what earns a curve a kind?
Nobody has stated it, and PR 1858 (yes) and PR 5652 (no) were decided without it. I propose: **a curve is a kind when its readers get closed-form answers from it and it is common, or when the fitted route cannot meet the mark on an ordinary pose. A formula at the intersection is not enough.** Line, circle and ellipse pass. Hyperbola and parabola fail as uncommon. `Spiric` passes today only by its second half, and so would its class.

## What would change my mind
- The finished compact fit, with those levers, still above about 0.5 s on crossing pipes, ball ∪ torus or this torus and block. Then the class kind is earned, covering the one-loop regime and replacing `Spiric`.
- A priced general door that gives most of the speed with no arm per reader.
- A stated need for fully proved results while dragging (50–150 ms). `[edges]` lets a preview march uncertified, so today there is none.

## The question for Ev
**Should a curve get a kind of its own only where its readers gain closed-form answers, or where a fitted spline cannot be made fast enough?** *Yes*: the curve of a rod through a ball stays a compact spline within ε, and `Spiric` retires once its poses are fast enough without it. *No*: each such curve is stored as its exact formula, in one kind replacing `Spiric`; edges are then exact and probably faster, and curve readers carry methods for it. Ask it after the compact fit is measured on the three pairs above, since that figure may answer it.
