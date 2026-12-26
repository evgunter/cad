---
id: the-interior-loop-guard-reads-two-whole-tori-where-the-faces-are-far-apart
kind: unit
title: The interior-loop guard refuses on a near-touch of two tori outside both faces, and stops both joins of the Klein bottle
status: closed
opened: 2026-12-23
priority: P0
cost: H
closed: 2026-12-24
---

Found by the lane that sweeps the Klein bottle's loop exactly
(`the-klein-bottles-loop-is-swept-exactly-along-its-two-arcs`), on main
729fe2165e, 2026-12-23.

## What

With the loop built by `path_sweep`, walls 3 and 4 of
`demos/tour/src/klein.rs` (the union and the subtract of bulb and loop)
refuse at ε 1e-6, 1e-9 and 1e-12:

```
CurvedPairUnsupported { InteriorLoopGuard, A 13v1 Torus, B 3v3 Torus }
```

- 13v1 is the bulb's inner blend from neck to flare (ring 0.55, tube
  0.325). 3v3 is half of the loop's outer wall on its 270° arc (ring 1.2,
  tube 0.275).
- The guard marches the two whole tori, and the march refuses
  `CellBudget { 200000 }`. The surfaces have a near-touch, a saddle with a
  gap of 0.40 mm, at (−0.234, 0, 2.656). Neither face is there: the blend
  ends at z = 2.58, and the loop's wall starts at z = 3 on that side.
- It takes 23, 89 and 498 s to refuse the union, and 20, 60 and 374 s the
  subtract. Some of those runs shared the box.
- At 1e-6 and 1e-9, of the 46 pairs that the guard reads, only 13v1
  against 3v3 and against 4v1 (the wall's other half) refuse. The tangent
  rim (cylinder to torus) and torus against cone pass.
- With the refusal skipped, in a patch that was thrown away, both joins
  build and mesh, and the union's volume less the subtract's is the loop's
  own to about 5e-15 at 1e-9.

`crates/geom-brep/README.md` says what the guard asks: whether a closed loop
can lie inside both faces, asked of the faces first (Ev, PR 10012: "yes of
course it should care about the actual faces and not the whole surfaces").
PR 10060 builds that for a spline wall against an implicit face. This is the
same rule for two implicit faces.

`work/secttorus/two-donuts-in-general-pose-stop-at-the-interior-loop-guard.md`
is the pair whose faces do overlap, and stays its own.

## Done when

- The guard asks two implicit faces whether they share a region that could
  hold a loop, before it reads the whole surfaces' section, and what it
  clears is proved clear.
- Both joins of the bottle build at the three ε, or stop at something else
  that is named and filed.
- Loops that do lie in both faces, down to the smallest that ε admits, are
  still found or refused, near the faces' edges too.

## The pose, and what moving it does (PR 10224)

| | centre | axis | ring, tube | its face |
|---|---|---|---|---|
| A, the inner wall's neck→flare blend | (0, 0, 2.58038) | z | 0.55, 0.325 | z from 2.418 to 2.580 |
| B, half of the loop's outer wall over the top | (1.2, 0, 3) | y | 1.2, 0.275 | the 270° from the neck's rim at z = 3 over the top |

B's residual on A at the saddle is −3.95e-4 m. On the two surfaces alone
(`pair_section` and `carry`, ε 1e-6 and 1e-9), with A moved along z by 0,
±1 mm or −10 mm the march refuses `CellBudget`, and by +10 mm it returns two
loops.

With the refusal skipped, the bodies are:

| | faces | solids | volume, ε 1e-6 | volume, ε 1e-9 |
|---|---|---|---|---|
| ∪ | 24 | 1 | 2.71488624749 ± 1.6e-7 | 2.71488624761 ± 3.3e-10 |
| ∖ | 18 | 2 (the bulb, and the disc in the loop's bore) | 2.12270998342 ± 1.6e-7 | 2.12270998354 ± 3.3e-10 |

Not run at 1e-12.

**The same two walls without the tour**:
`crates/sweep/tests/two_torus_walls_apart_whose_tori_nearly_touch.rs` puts
each on a small solid of its own. The solids are disjoint, so their union
stops one door earlier, at the containment fallback's extent scan
(`FallbackExtentUnsupported`, on the blend's torus), because the same march
refuses. It takes 2.4, 5.6 and 25 s at ε 1e-6, 1e-9 and 1e-12. The guard's
own door is pinned only by the tour's `klein::join_pinned`.

## What the two faces' reading does here

The guard asks two implicit faces themselves whether a closed loop can lie
inside both (`crates/geom-brep/README.md`, "What the boolean's
*interior-loop guard* asks"). Both of
the bottle's joins build at the three ε. Of the 46 pairs that the guard
reads there, 24 are put to the two faces and all clear, in 17 to 255 ms each
(opt 1); the surfaces' closed forms clear the other 22.

| | faces | ε 1e-6 | ε 1e-9 | ε 1e-12 |
|---|---|---|---|---|
| ∪ | 24 | 2.71488624749 ± 1.6e-7 | 2.71488624761 ± 3.3e-10 | 2.714886247608 ± 3.8e-11 |
| ∖ | 18 | 2.12270998342 | 2.12270998354 ± 3.3e-10 | 2.122709983543 ± 3.7e-11 |

**The extent scan is the same reading**: the no-crossings path certifies its
pairs by the guard's own function (`pair_verdict`), so the two disjoint
solids unite too, at the three ε in 0.25 s each
(`two_disjoint_solids_with_nearly_touching_tori_unite`).

The tour holds the two joins (`klein::joins_measure`).

## Closed (2026-12-24)

By PR 10298. What the faces' reading still leaves to refuse is
`the-two-faces-reading-leaves-some-ends-of-a-face-unread`.
