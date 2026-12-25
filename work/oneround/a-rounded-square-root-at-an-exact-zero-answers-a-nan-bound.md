---
id: a-rounded-square-root-at-an-exact-zero-answers-a-nan-bound
kind: issue
title: Rounded::sqrt answers a NaN bound at an exact zero, which conic_cone_residual reaches where the conic's point is the apex
status: open
opened: 2026-12-25
priority: P4
cost: E
---


`Rounded::sqrt` (`crates/geom-core/src/running.rs:183`) bounds the
operand's share by the smaller of `δ/(2√x)` and `√δ`:

```rust
let share = (self.error / (T::from_f64(2.0) * value)).min(self.error.sqrt());
```

At `value = 0, error = 0` the first is `0/0 = NaN`, and `Real::min` at
`f64` answers NaN where either operand is NaN, so the bound is NaN. The
method's doc says that `√δ` holds at the origin, and the module's says
that a chain of exact zeros reports the zero error it has.
`Rounded::hypot` holds there, being written with no division.

**An operand of exactly zero error is what a sum of squares gives at the
origin, even where its terms carry one.** `Rounded::square` charges
`2|v|·δ + u·v²`, which is `0` at `v = 0` for any `δ`: the dropped `δ²` is
the whole error there. So a repair of the division alone would answer a
zero bound for a length that is off by `δ`.

**The caller.** `geom_brep::implicit::conic_cone_residual`
(`crates/geom-brep/src/implicit.rs:836`) takes the distance from the
cone's axis as `(w₀² + w₁² + w₂²).sqrt()`. Where the conic's point
computes to exactly the apex, its residual's bound is NaN. Example: a
unit circle about `(1, 0, 0)` with `u_ref = (−1, 0, 0)`, read at
`θ = 0` against a cone with its apex at the origin. The point is
`(0, 0, 0)` exactly, with an error of a few units of roundoff. The
readers are `curve_face::conic_quadric`'s `cone_ladder` and its
through-the-apex arm: the first meters a root's slack on this residual,
the second reads the residual's side at each end of a root's bracket.

**Effect.** At `f64` a NaN bound should refuse and not decide wrongly,
since `sign_within` refuses a NaN margin. Not verified: that a shipped
pose asks for the residual at exactly the apex (the ladder refuses a
root near it, and the through-apex arm brackets its other roots). All of
this was found by reading, and nothing was run.

**Repair.** Read `rho` as `w[0].hypot(w[1]).hypot(w[2])`, whose bound is
1-Lipschitz in each term and holds at the origin (its value may differ
from today's in the last bits), and then delete `Rounded::sqrt` if no
other caller is left. The row to add is the example above, asserting a
finite bound that is no less than the point's own.
