# Designer C, reconciliation round 2

## Answer: I hold the kind, and change the reason
**Store the edge as its formula, in one kind for the class that replaces `Spiric`; fit every curve with no formula.**
(`likely`) Speed is no longer my reason. At `f64` and one ε, A is right: a compact spline gives every reader what it
needs, about five times slower. What decides it is a scalar at which a spline cannot be evaluated.

## The fact that decides it
**A fitted section exists at `f64` only.** `SsiLane`, which makes it, is "constructed at `f64` alone", and at `Interval`,
`Sym` and a dual it answers `None` (`work/certread/a-certifying-scalar-holds-an-option-of-a-lane-it-has-no-constructor-for.md`).
That is more than an unbuilt arm. `crates/geom-core/README.md` DL5.2 calls a formula "data the model determines", built at
the scalar, and a fitted curve "a proposal", which DESIGN `[scalars]` admits "only if every member of the box is then within
the band". Over a box of parameters wider than ε no one spline is within ε of every member, so it refuses. DESIGN's reach
goal is error propagation as "the same function evaluated at a different scalar, not a rewrite" (`[pure-model]`). So under
the fit alone, the tolerance stack-up of a part with an off-centre hole in a round wall has no answer, and the same part
with an on-centre hole has one. Under the kind both are the same function.

## The readers, one by one
| reader | with the formula `A(θ) ± √D(θ)·B` | with a compact spline | written |
|---|---|---|---|
| a point and its derivatives | plain arithmetic at any scalar | `f64`; over a wide box, a refused proposal | once |
| a point's parameter (the foot) | the ruling's or parallel's angle, read off | an iterative search | per chart kind |
| the image in a face's chart | exact on the side whose angle is `θ` | through the chart's inverse, proved per span | per chart kind |
| area and flux of a face | certified quadrature of a smooth integrand in `θ` | per-span rational rims | per face kind |
| where a later face crosses it | one residual in `θ`, bisected | the certified walk, which exists | once |

- **I withdraw round 0's claim** that the kind's proofs "hold by construction": PR 5652 made every carrier owe the bound
  between samples, as A said. The formula saves size there, not obligation.
- **Nothing in the last column is per pair** (B's test). A's count against it is fair: three of `Spiric`'s arms are still
  missing, and a fitted edge has all three by the general route. The kind has to land whole.
- **A user sees** time at `f64`, and near a tangency a refusal the formula would not give. Over a box: an answer or none.

**What would change my mind.** A's case (the fit is the one route every curve needs, a kind can come later with nothing undone, reader arms are part of
the final state) I accept. I would move to it on any of: a meaning for a fitted section over a box wider than ε, at a cost
near the `f64` one (I know of none; `unsure` that it is impossible); Ev saying that error propagation need not reach found
curves yet; or a reader of the one form that must know which pair the curve came from.

## The question beneath, and the question for Ev

Every round weighed `f64`. **What is a found curve over a box of parameters?** The kind follows from that answer.
**Should a part whose curved faces meet in a curve with an exact formula (a hole drilled off-centre through a ball, two
unequal pipes) evaluate over a range of its dimensions, as a part with an on-centre hole does today?** On yes, the curve is
stored as its formula, in one kind that replaces `Spiric`, with its operand door, quadrature and import. On no, it is a
compact spline (about 0.3 s, `f64` only), and `Spiric` stays the one such kind until the question is asked again.
*Not checked*: that a `Spiric` edge evaluates over a box today (its type is generic). No build was run this round.
