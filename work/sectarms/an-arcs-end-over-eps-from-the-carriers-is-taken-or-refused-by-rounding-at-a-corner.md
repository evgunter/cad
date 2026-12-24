---
id: an-arcs-end-over-eps-from-the-carriers-is-taken-or-refused-by-rounding-at-a-corner
kind: issue
title: At a corner of the wall's domain, an arc's end more than ε from the carrier's is taken or refused by rounding
status: open
opened: 2026-12-23
priority: P2
---


Found by the review of #10054 (2026-12-23), on b8b9f537b at opt 1. By the
code it is older than that PR; the base was not run.

## What happens

The wall is `z = kx + dε` over the unit square, the partner the plane
`z = 0`, the carrier the wall's own row `x = 0` from corner to corner
(`c0_wall` and `declared` in `crates/geom-brep/tests/ssi_limb3_one_arc.rs`).
The exact curve stands `|d|ε/k` from the carrier, and so does its end from
the carrier's. Limb 2 passes while the carrier is within ε of the wall,
`|d|/√(1 + k²) ≤ 1`.

| k | ε | d = −0.99 | −1.01 | −1.05 | −1.1 | −1.2 | −1.3 | −1.5 |
|---|---|---|---|---|---|---|---|---|
| 1 | 1e-12 | certifies | `Short` | `Short` | certifies | `Short` | certifies | limb 2 |
| 1 | 1e-9 | certifies | `Short` | `Short` | `Short` | `Short` | certifies | limb 2 |
| 0.5 | both | certifies | `Short` | `Short` | `Short` | limb 2 | limb 2 | limb 2 |

At `k = 1` the answer has no order in `d`, and an arc whose end is 1.3 ε
from the carrier's certifies. By limb 2's bound that can reach √2 ε at this
slope. A carrier with its ends inside the row, `(0.1, 0.9)`, certifies at
every `d` from −0.99 to −1.3 at both ε.

## The cause, read off the code and not traced

`end_reading` (`crates/geom-brep/src/ssi/one_arc.rs`) takes an end as
reached where the slice through it holds a solution (`holds_zero`), and
asks that solution no distance. Only where the slice does not answer does
`near_end` ask for ε. Through a corner of the domain the slice enters the
window or misses it by the rounding of its direction, so rounding picks
which of the two readings answers.

## What would close it

One standard for an end, whichever reading finds the solution: within ε of
the carrier's end, or a stated reason why a solution across the slice needs
no distance. Then a row over the table's poses whose verdicts are ordered
in `d`.
