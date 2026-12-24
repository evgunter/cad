---
id: a-cut-body-less-its-tool-moved-within-the-band-refuses-past-the-glue
kind: issue
title: A body cut by a rod refuses the same rod moved by under the zero band, though the walls glue: a ball and a cone, by the direction of the move
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by the lane on `a-ball-cut-by-a-rod-combines-with-neither-again`,
2026-12-24.

## What

A body less a rod, less the same rod again moved square to its axis by
less than the zero band, which is the distance the glue door allows. At
1e-6, in release, the move in zero bands and the direction it goes:

| Move | Torus | Cone | Ball |
| --- | --- | --- | --- |
| 0.99 along `x` | builds | builds | builds |
| 0.5 along `y` | builds | builds | `Coincidence(Sectors)`, 1.007e-6 |
| 0.99 along `y` | builds | `Euler(DescriptionUncertified { Incidence })`, 1.006e-6 | `Coincidence(SectorSide)`, -1.1e-6 |
| 0.99 between them | builds | `CurvedPierceUnsupported` | `Coincidence(Sectors)`, 1.4e-6 |
| 0.9999 along `x` | `CurvedPierceEscalated { CurveMeeting }`, 1.0002e-6 | builds | `CurveMeeting`, 1.0015e-6 |

At 1e-9, the refusals differ. The torus refuses 0.99 between them, at the
description's own incidence (1.008e-9), and builds the others. The cone
builds along `x` and `y` and refuses the same between. The ball refuses along
`y` from 0.5 on and between, and builds along `x`.

Every refusal is typed, and every margin is just past the zero band: the
move and the edge's own fit error add up to it. The bodies are those of
`crates/sweep/tests/a_cut_body_answers_its_own_tool_again.rs`.

## Why

Not traced. The readings that refuse are not of the two glued faces: at
the ball's corner a pair that the glue did not decide is read parallel, and
the cone's minted edge is certified against a surface it does not come
from.

## Done when

Each move builds, or the page on C4 (`crates/topo/README.md`) says which
readings past a glue at the edge of the band may still refuse.
