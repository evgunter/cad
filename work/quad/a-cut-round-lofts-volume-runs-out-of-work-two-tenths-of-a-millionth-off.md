---
id: a-cut-round-lofts-volume-runs-out-of-work-two-tenths-of-a-millionth-off
kind: issue
title: A round loft cut by a plane runs out of the volume's work budget 2.2e-7 m³ off, where the whole loft reads to 1e-10
status: open
opened: 2026-12-25
priority: P3
cost: M
---

Found by PR 10867, whose rows hold a union's volume to an integral.

## Measured

The loft of three circles of radius 1, 1.4 and 1 at `z = 0, 1, 2`, degree 2,
kept at `x ≤ 0.3` by a boolean, ε 1e-9. `topo::mass_properties` at
`Settle::Resolution`, within the suites' `pinned_budget`, against an
integral of the sections good to 6e-11 m³:

| resolution | whole: miss | whole: pad | cut: miss | cut: pad | cut: stop |
|---|---|---|---|---|---|
| 1e-6 m | 4.1e-8 | 9.3e-6 | 3.5e-6 | 8.6e-6 | `Met` |
| 1e-7 m | 2.5e-9 | 5.8e-7 | 2.2e-7 | 5.4e-7 | `Met` |
| 1e-8 m | 6e-11 | 3.6e-8 | 2.2e-7 | 4.4e-7 | `Wall` |
| 1e-9 m | -6e-11 | 9.1e-9 | 2.2e-7 | 4.4e-7 | `Wall` |

A brick joined on the cut face leaves the miss as it is. The two section
edges lie within 1.2e-10 m of the wall, at 2001 points each, so the body
isn't what is off. The bracket holds the integral at every width.

## Owed

Say what the cut wall's lane spends its work on, and whether the whole
wall's lane, which converges, can carry more of it. The miss is about half
the pad, so a rule that converges faster would pay, unlike the grazing
split of `a-cut-cylinder-walls-volume-pad-converges-an-order-slower-than-its-error`.
