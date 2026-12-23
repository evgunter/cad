---
id: a-near-tangent-pair-of-tori-exhausts-its-march-past-both-faces
kind: issue
title: Two torus walls that stand apart refuse a join, since the guard marches their whole tori, which come within 0.40 mm of a tangency past both faces
status: open
opened: 2026-12-23
priority: P0
cost: H
refs: [two-donuts-in-general-pose-stop-at-the-interior-loop-guard, the-interior-loop-guard-has-no-spline-by-curved-analytic-arm, 10012]
---

Found by the lane that put the Klein bottle's loop on `path_sweep`. P0 by
`work/README.md`'s "A blocker does inherit the band of what waits on it":
`curved-demo-joins-build` names this row for klein walls 3 and 4, which
both stop here and nowhere else.

## What

The bulb ∪ the loop and the bulb ∖ the loop (`demos/tour`, `klein::bottle`)
are joined, described and gated, and then refuse at every ε (1e-6, 1e-9,
1e-12), pinned by `klein::join_pinned`:

```
CurvedPairUnsupported { site: InteriorLoopGuard, A 13v1 Torus, B 3v3 Torus }
```

The pose, in metres:

| | centre | axis | ring, tube | its face |
|---|---|---|---|---|
| A, the inner wall's neck→flare blend | (0, 0, 2.58038) | z | 0.55, 0.325 | z from 2.418 to 2.580 |
| B, half of the loop's outer wall over the top | (1.2, 0, 3) | y | 1.2, 0.275 | the 270° from the neck's rim at z = 3 over the top |

**The faces are apart.** The loop's wall is above z = 3 near the neck, and
the blend ends 0.42 m below that.

**The whole tori are nearly tangent between them.** B's residual on A has
a saddle at (−0.234, 0, 2.656) of −3.95e-4 m. The guard reads the pair from
its march (`section_cert::of_carried`), and the march refuses
`SsiError::CellBudget { budget: 200000 }`, so the pair is `Unmarched`.
Measured on the two surfaces alone (`pair_section` and `carry`, ε 1e-6 and
1e-9), moving A along z:

| A moved by | the march |
|---|---|
| 0, ±1 mm, −10 mm | `CellBudget` |
| +10 mm | two loops |

**It is the only pair in the way.** Of the 46 pairs the guard reads at ε
1e-6 and 1e-9, the two that refuse are A against B and against the wall's
other half. With their refusal skipped in a throwaway patch, both joins
build, mesh and measure:

| | faces | solids | volume, ε 1e-6 | volume, ε 1e-9 |
|---|---|---|---|---|
| ∪ | 24 | 1 | 2.71488624749 ± 1.6e-7 | 2.71488624761 ± 3.3e-10 |
| ∖ | 18 | 2 (the bulb, and the disc in the loop's bore) | 2.12270998342 ± 1.6e-7 | 2.12270998354 ± 3.3e-10 |

At 1e-9 their difference is the loop's own volume, 0.59217626406536, to
5e-15. Not run at 1e-12.

## What a fix has to supply

Either is enough for this pose:

- **The two faces asked first**, for two implicit faces. PR 10012's rule
  asks the guard's question of the faces before the surfaces, and PR 10060
  builds it for a spline face against an implicit one. Here no part of
  either face is near the other.
- **A march that separates the arcs at a saddle this shallow**, which is
  4e5 times ε at 1e-9. That also serves two such tori whose faces do run
  through the saddle.

## The cost of getting there

The joins take 20 s and 23 s to refuse at 1e-6, 60 s and 89 s at 1e-9, and
374 s and 498 s at 1e-12 (`ci-tour` profile, some of them side by side on
four cores). Where that goes was not profiled.
