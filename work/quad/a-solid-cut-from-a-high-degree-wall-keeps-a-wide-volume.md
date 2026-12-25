---
id: a-solid-cut-from-a-high-degree-wall-keeps-a-wide-volume
kind: issue
title: A solid cut from a rational wall of degree 21 or more keeps a volume up to 400 times wider than was asked
status: open
opened: 2026-12-24
cost: M
priority: P3
---


Found by the review of PR 10431 (LATHE), and measured again at its end. The
solid is 2 m tall with one elliptic wall `(p, 1)` with uneven weights, 0.4728 m³. "Top" is the
brick `[-1, 2] × [-1, 2] × [1.5, 3]` and "pin" is
`[-1, 2] × [0.6, 0.8] × [0.6, 1.4]`. Each cell is the volume's half-width in m³
and the measurement's stop, at a resolution of 1.024e-6 m.

| degree | top, subtract | top, intersect | pin, subtract | pin, intersect |
|---|---|---|---|---|
| 11 | 1.07e-6 `Met` | 1.74e-6 `Wall` | 5.46e-6 `Wall` | 1.1e-7 `Met` |
| 21 | 1.26e-5 `Wall` | 1.92e-5 `Wall` | 5.40e-5 `Wall` | 5.4e-7 `Met` |
| 29 | 3.46e-4 `Wall` | 5.11e-4 `Wall` | 1.44e-3 `Wall` | 1.6e-7 `Met` |

Main reads the same at 11 and refuses the solid past it. The whole wall is
±2.8e-6 and `Met` at each degree. Every wide answer says that it stopped short, so
no verdict is false.

**Not traced**: which term is wide. A brick through the wall's corner,
`[0.5, 2] × [0.4, 2] × [0.7, 3]`, does not show it: ±2.2e-6 at 11, 16, 23 and 29.

`tables.sh bool` in `review-10431/` on `lathe/review-10431` takes the
half-widths again.

## Done when

The term is named, and a cut wall's width no longer grows with its degree.
