---
id: a-block-ten-bands-off-a-lofts-rim-unions-to-a-lune-too-narrow-to-read
kind: issue
title: A block that stands ten times eps past the plane of a loft's rim refuses its unions as a ResultInvalid
status: open
opened: 2026-12-29
priority: P2
cost: M
---


The degree-2 loft of square half-widths 1, 1.4, 1 at z = 0, 1, 2, and a block
x from 0 to 1 + d, y from -0.5 to 0.5, z from 1.5 to 3: its side stands `d`
past the plane x = 1 that holds the loft's top rim.

| d over ε | ε 1e-9 | ε 1e-6 |
| --- | --- | --- |
| 3, 5 | `Escalated`, `Containment` | the same |
| 10 | `Escalated`, `Containment` | the union in both orders and the block less the loft: `ResultInvalid` |
| 30 to 3000 | builds, right volumes | the same |

At 10 and ε 1e-6 the loft less the block and the common part build, at the
right volumes. The same three answers refuse with and without the reading
that a spline a plane holds lies on it, on main `c8dd1fbfa51` with it and on
`5b59d211b94` without.

The findings are `TiedVertexUnread { cause: Narrow(Zero) }`
(`crates/topo/src/tied_vertex.rs`): two edges that leave a vertex along one
ray and part by less than the band's zero over the shorter. That is a limit
of the kernel and not a fault (`ROW_TWO_WITH_A_LEVER`,
`crates/topo/src/finish.rs`: "no act reads a lune that narrow yet"), though
the boolean's name for it is `ResultInvalid`.

P2 and not P1: no body is wrong, and the window is under thirty times ε.

Not traced: which two edges tie at each vertex.
