---
id: one-spirics-bound-is-read-over-the-whole-turn-and-not-the-shared-stretch
kind: issue
title: Two copies of one spiric arc that part by a fraction of the zero beside a rim refuse, since the bound is read over the whole turn
status: open
opened: 2026-12-29
priority: P2
cost: E
---

`curve_pair::one_spiric` (`crates/geom-brep/src/curve_pair/one_spiric.rs`)
bounds how far two spirics part by the least and the most of `f` over the
whole turn. Beside the hole's rim `f` is small at the pinch, so the bound is
loose for an arc that stays clear of the pinch, and the pair goes to the walk,
which cannot read it.

PR 12226, closed for PR 12141, read the same bound over the stretch that the
two spans share. Each was run with the planar lane reading a spiric. The torus
of radii 2 and 1 is cut `n` zeros past its hole's rim, a stretch clear of the
pinch is kept, one part is moved a fraction of the zero, and the two are
united, in both orders:

| ε | `n` | moved | the whole turn (12141) | the stretch (12226) |
|---|---|---|---|---|
| 1e-9 | 1e7 | 0.2 zeros | `CurvedPierceUnsupported` | builds |
| 1e-6 | 1e4 | 0.2 zeros | `CurvedPierceUnsupported` | builds |
| 1e-9 | 1e6 | none | builds | `CurvedPierceUnsupported` |
| 1e-6 | 1e3 | none | builds | `CurvedPierceUnsupported` |

No volume was wrong with either, and every other answer is a typed refusal. Moved 0.5 zeros, both refuse; at
many of the cuts the stretch's bound is in band and escalates
(`CurvedPierceEscalated`), where the whole turn's sends the pair to the walk.

**So the stretch is a second reading, and not a replacement**: neither bound
decides every pair that the other does.

**Done when** both rows of each kind build in both orders, and a bound in band
escalates as in band.
