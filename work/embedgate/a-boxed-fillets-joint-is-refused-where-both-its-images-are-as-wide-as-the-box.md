---
id: a-boxed-fillets-joint-is-refused-where-both-its-images-are-as-wide-as-the-box
kind: issue
title: A boxed fillet's joint is refused: the spread of its two images is read off enclosures as wide as the box
status: closed
opened: 2026-12-29
closed: 2026-12-29
priority: P1
---

## Finding

Main refuses a valid body over a box since 6d3f38b277e (PR 12028). The body is `sweep`'s `a_boxed_fillets_joints_are_read_by_the_census`: an L whose inner corner is filleted at 0.5, extruded by 0.5, at `Sym<Interval>`, with the radius or one leg's direction boxed by ±1e-4. Found and bisected by the landing census (`embedgate/landing-census`), at ε 1e-9 on a budget of 65,536 pairs:

| Main at | Verdict, for each of the three boxed values | Splits |
|---|---|---|
| 8a08b290093, before PR 12028 | Embedded | 2 |
| 6d3f38b277e, PR 12028 | Refused, out of pairs | 65,506 |

The pair is the fillet's cylinder and the plane wall it runs into, across their tangent joint. That test did not ask the embedding question, so nothing went red.

## Why

`one_spread` in `crates/topo/src/injective.rs` holds how far the two faces' images of the shared edge lie past each other to one ε, each image read by its value. Over the box each value is an enclosure as wide as the motion. The two move together at every member, and plain intervals have lost that, so their difference is as wide as both and no smaller cell is narrower.

Before PR 12028 each image was taken for zero by the separator's membership, and each was conceded ε for itself.

An earlier head of PR 12028 held such a pair by what tier 3 had recorded of each image. It was taken out, as no test in the fast sets of topo and sweep reached it. It would not have served here: it asked a record of both faces, and a cylinder keeps none.

## Fixed

2026-12-29. Where the two values do not decide, `one_spread` holds the sum of what tier 3 decided of each image's distance from the edge's own curve, at every member (`recorded_off`). A plane's is check 5's residual, which over the box is an identity on all three joints and counts nothing, though its enclosure is up to 400 ε wide. The cylinder's counts the whole ε that its row is certified within. So the sum is ε, and the body is embedded within 256 pairs. The test asks it now.

What this does not hold is `over-a-box-the-spread-is-held-only-beside-a-plane-on-a-line`.
