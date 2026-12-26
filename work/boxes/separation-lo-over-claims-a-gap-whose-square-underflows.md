---
id: separation-lo-over-claims-a-gap-whose-square-underflows
kind: issue
title: Aabb::separation_lo over-claims a gap under about 1e-154: its square underflows and the four-ulp shave does not cover it
status: open
opened: 2026-12-25
priority: P4
cost: E
---

Found by inspection in a code-quality scan. The arithmetic was replayed in
Python doubles; the Rust was not run.

## What

`Aabb::separation_lo` (`crates/bvh/src/aabb.rs`) promises a certified lower
bound on the distance between two boxes. It rescales gaps past `2^512`
because their squares overflow, and says of the rest that "below the
threshold nothing is scaled", with four ulps shaved for a relative error of
"at most ~4 * 2^-53". That error bound is false where a square is
subnormal: it then rounds by an absolute half of `2^-1074`, which can be a
large part of the square.

Two boxes apart on one axis only, one ending at 0 and the other starting at
`2e-162`: the gap's square `4e-324` rounds up to `5e-324`, its root is
`2.22e-162`, and the answer, four ulps under that, is 11% **over** the true
distance. Over a sweep of gaps up from each size, the worst answer over the
true gap was

| gap | worst ratio |
|---|---|
| `2e-162` | 1.15 |
| `1e-161` | 1.012 |
| `1e-158` | 1 + 1.1e-8 |
| `1.2e-155` | 1 + 7.5e-15 |
| `1e-154` and up | under 1 |

`Bvh::within` drops an item whose `separation_lo` is above its `pad`, so at
`pad = 2e-162` it drops the box above, which is within the pad. Gaps this
small lie far below any modelled length, so no model is known to meet it:
what is wrong is the claim, and the doc that argues for it.

## A fix

Scale the other end too: where the widest gap is under a threshold,
multiply the gaps by `2^512` and the root by `2^-512`. The scaling up is
exact. The scaling back can round where the answer is itself subnormal, so
the shave has to come after it there. The threshold wants room above
`2^-512`, `2^-480` say: at `2^-512` itself the widest square is still
subnormal, and a smaller gap's square beside it rounds by a few ulps of
the sum. Above `2^-480` a subnormal square's rounding is far under one.
The doc's error argument then names both ends.

`separation_lo_never_exceeds_a_real_separation`
(`crates/bvh/tests/proximity.rs`) should draw gaps this small, with the
true distance taken by a method that does not square them unscaled.

## Read 2026-12-26 (nothing run)

Still so in the code: `Aabb::separation_lo` (`crates/bvh/src/aabb.rs`) sets
`scaled = widest > UP` and has no lower threshold, then shaves four
`next_down`s whichever branch ran. In the scaled branch the shave already
comes after the multiply back by `UP`, so a small-gap branch that scales back
before those four steps gets the order this row asks for with no other change.
