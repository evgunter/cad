# Round 3, designer B

## Answer: I move to the kind. One kind for the whole square-root class, replacing `Spiric`; the finished compact fit for every other curve. `likely`, and close
This is my third move, so I tie it to the test I wrote in round 2: the class kind is earned if the finished fit is "still above about 0.5 s on crossing pipes, ball ∪ torus or this torus and block".
## What decided it
1. **The fit misses on all three**: 0.57–0.71 s, 0.63 s and 1.25 s. I had allowed for two levers that the figures do not list as built: skipping the tube, and taking each reading once. In my 48-span profile the tube was a fifth of the work. Taking both generously, crossing pipes and ball ∪ torus might just reach 0.5 s, and the torus and block would not (`likely`, not measured).
2. **The cost is per loop.** An oval costs 3.7 × 10⁹ instructions fitted and 0.19 × 10⁹ as `Spiric`, about 20 times less, on nearly the same shape. Ten pins through a pipe in one operation cut 20 loops: about 6 s at the fit's measured rate per loop, and about half a second at `Spiric`'s (extrapolated). Ev called multi-second booleans unusable, and that is an ordinary part.
3. **My round-2 dilemma was overstated.** I said that readers going through one general door would pay about what a fit costs. But `Spiric`'s certificate already goes through that door (`carrier_net`) and the whole operation is still 20 times cheaper. That does not price the other readers, but it removes my ground for calling speed and "written once" exclusive.
4. **The rule below fits both of Ev's rulings, and my round-2 rule did not.** Mine passed `Spiric` only for as long as the fit was slow, so the kinds would have followed a benchmark.

**The box check did not decide it.** It shows no curved pose building over a useful box today, so C's advantage is one of principle. And I think a fit could have it too: choose the knots at `f64`, take the sample points from the formula at the scalar, and the control points are then built there and not proposed (`likely`, unbuilt). That answers C's "I know of none" for this class, since the class has a formula.
## The rule: what earns a curve a kind
> **A curve has a kind of its own when ordinary parts have it, it is a formula in the data of what defines it, and no existing kind serves: either none can hold it exactly, or its readers get closed-form answers that the existing kind cannot give. The kind is the whole class that one form states, never one pair or one pose. A curve with a formula that an existing kind holds exactly is stored in that kind, and a curve with no formula is fitted.**

| Curve | Verdict |
|---|---|
| Line, circle, ellipse | Kinds. A spline can hold them, but they are everywhere and their readers get roots, areas and file entities in closed form. |
| Hyperbola, parabola | No kind. A rational spline holds them exactly, and they are uncommon. |
| Square-root class | A kind. No spline holds it, and off-centre holes, pipe joints and flats cut through a torus are ordinary. |
| `Spiric` | Not a kind of its own: one pose of that class. |
| Torus with a tilted cylinder; any spline section | No formula: fitted. |
| *Not raised before:* a helix, as on a thread | A kind once the kernel makes threads: a formula, common, and no spline holds it. |

- **PR 1858** gave the spiric a kind and wanted the fit "for the cases where it's not something we already have a special case for". The rule agrees, and widens that one pose to its class. **PR 5652** refused kinds for curves that a rational spline holds exactly and that Ev took to be rare. The rule gives the same answer for those two reasons. Neither ruling needs to be reversed.
## Text to change in `crates/geom-brep/README.md`
- **C1, rung 2**: "An ellipse, or a *root curve*: a point that moves with an angle, `A(θ) ± √D(θ)·B(θ)`. It is the section wherever each ruling of a cylinder or cone, or each parallel of a torus, meets the other surface where a quadratic says. A torus cut by a plane parallel to its axis is one case."
- **C1, rung 3**, first sentence: "The section has no such formula, as with a spline, or a torus and a tilted cylinder."
- **C1, the closed kinds**: "line, circle, ellipse, root curve, NURBS and periodic spline", followed by the rule above.
- **C1, new bullet**: "A fitted curve is as small as its certificate allows. Its spans come from the curve's shape and ε, never from the steps of the search that found it."
- **C5**: rungs 1 and 2 gain the class, and rung 3 becomes "every pose with no formula". DESIGN `[surfaces]`' list of curves changes with it. Until built, each carries *Not yet* and its row.
## The strongest argument left against me
**Nobody has built the kind.** Its speed is a neighbour's, and that neighbour is still refused against every curved face, needs 1,330 lines for its volumes, and has 34 open rows naming it. A fitted edge has all of that by one route that must exist anyway. If the class needs a method per reader *and* per face kind, A is right that this price is paid for good. So the first unit should be ball × rod end to end, both regimes, with its edges as operands. If it is not at least about 5 times cheaper than the fit, or a reader must ask which pair a curve came from, stop and keep the fit.
## The one question for Ev
**Is this the rule for when a curve gets a kind of its own?** *Yes*: the edge of an off-centre hole through a ball is stored as its exact formula, in one kind that replaces `Spiric`, probably near 0.1 s; hyperbolas stay NURBS, and everything without a formula uses the compact fit. *No*: that edge stays a compact spline within ε, at about 0.3 s for one hole and more for each further loop, with less code to keep; then `Spiric` needs a ruling of its own.
