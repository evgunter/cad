---
id: a-flat-face-and-a-wall-sharing-one-edge-refuse-at-the-least-eps-where-a-cap-cuts-a-rod-near-anothers-axis
kind: issue
title: A flat face and a cylinder's wall that share one edge refuse the embedding question at the least eps, where a cap cuts a rod near another rod's axis
status: open
opened: 2026-12-28
priority: P2
cost: M
---

## Finding

Two unit rods square to each other, one capped `d` past the other's axis.
Union, intersection and difference, either rod capped, in both orders, as
built and turned: 72 bodies at ε 1.37e-12, asked whole with 65,536 pairs on
main `d9d1190aedf`. `d` is `√(2·1.1·b)` and `√(2·1.3·b)` for the band's
upper edge `b`, and 1e-4.

| op | bodies | embedded | refused |
| --- | --- | --- | --- |
| union | 24 | 0 | 24 |
| intersection | 24 | 24 | 0 |
| difference | 24 | 12 | 12 |

Main embeds every one of the differences and intersections at 1e-9 and 1e-6,
and refuses there only the unions of `two-walls-cut-off-just-short-of-their-node-refuse-within-two-bands-of-it`.

**Each refused body has exactly two refused pairs** of this kind, asked pair
by pair with 4,096 pairs: a plane and a cylinder that share one edge, alike at
`d` = 5.5e-6 and 1e-4, so nearness to the band is not what makes them. In a
union each refuses `Uncertified { arm: Departure, spent: Some(40) }` after
about 800 to 1,350 splits; in a difference the pair spends its budget. The
eight unions of `two-walls-cut-off-just-short-of-their-node-refuse-within-two-bands-of-it` have two refused pairs of walls besides.

PRs 10175 (`c52228dab61`) and 10438 (`9dd9ff839e2`), at their own heads,
refuse the same kinds of pair in the unions asked.

## Open

Not traced: which reading stops, at which quantity, and how far it is from
being told. 1.37e-12 is the least ε that main admits, so the margin may be
below what the scalars carry; if so, the row says that with the numbers and
closes.
