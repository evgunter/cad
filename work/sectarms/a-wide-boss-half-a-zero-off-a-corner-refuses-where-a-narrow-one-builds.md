---
id: a-wide-boss-half-a-zero-off-a-corner-refuses-where-a-narrow-one-builds
kind: issue
title: A boss half a zero off its plinth's corner refuses or builds by how wide it is
status: open
opened: 2026-12-25
priority: P2
---


A loft that stands on another, one corner of its foot half a zero of the band
from the other's corner, unites or refuses by how wide it is. No such pose gave
a wrong body.

## Seen

The plinth is the square loft of half-widths 1, 1.3, 1 at `z` 0, 0.5, 1. The
boss stands on `[0, 1] × [y0, y1]` at `z = 1`
(`crates/sweep/tests/walls_that_share_a_side.rs`, `plinth` and `boss`). Both
orders of the union answer alike.

| foot, `y` | off by 0, ±0.3 ε | off by ±0.5 ε |
|---|---|---|
| `[0.2, 1 + off]` | unites | unites |
| `[-1 + off, -0.2]` | unites | unites |
| `[-0.3, 1 + off]` | unites | `CurvedPairUnsupported`, site `InteriorLoopGuard` |
| `[-1 + off, 0.3]` | unites | `CurvedPairUnsupported`, site `InteriorLoopGuard` |

The ±0.5 refusals of the last foot were seen at ε 1e-9, 1e-6 and 1.37e-12, the
rest of the two wide feet at 1e-9 alone. At ±0.9 ε the narrow boss refuses too.

At ±0.5 ε the two corners are one point, so the pose is as well-posed as at
±0.3 ε. Which part of the guard's reading refuses was not traced.
