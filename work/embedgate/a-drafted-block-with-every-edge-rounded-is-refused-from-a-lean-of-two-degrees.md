---
id: a-drafted-block-with-every-edge-rounded-is-refused-from-a-lean-of-two-degrees
kind: issue
title: A drafted block with every edge rounded is refused at a corner ball from a lean of two degrees, at any radius
status: open
opened: 2026-12-29
---

## What

The unit cube, its four walls drafted by an angle about `z = 0` (`topo::draft_faces`), then every
edge rounded at one radius (`fillet_edges`). The bodies build, and
`topo::clearance::embedded`, asked of all faces, answers `Uncertified` at the departure:

    Refused(Uncertified { a: FaceKey(3v1), b: FaceKey(8v3), shared: Vertex(VertexKey(20v1)), arm: Departure, spent: Some(40) })

Measured on main `74957e1e67c`:

| lean | radius | ε | answer |
|---|---|---|---|
| 0° | 2.2 to 20 Kε | 1e-9, 1e-6 | embedded |
| 1° | 3 Kε | 1e-9 | embedded |
| 2°, 3°, 5°, 10°, -10° | 0.1 | 1e-9 | refused |
| 10° | 2.2, 3, 6 Kε | 1.37e-12, 1e-11, 1e-9, 1.5e-9, 1e-6 | refused, but for 2.2 Kε at 1e-11, which ran past ten minutes |
| 10° | 100 and 10⁴ Kε | 1e-9 | refused |

So it is not the small ball's refusal (`a-flat-and-a-tiny-corner-ball-refuse-at-the-departure-at-the-least-eps`),
which is of a cell further from a shared arc than its own width: PR 12119, which cures that,
leaves these as they are.

## Not known

Why. The pair named is the first cut past the depth floor and need not be the one that never
parts. What a lean changes is the ball's chart: its pole is on one of its three feet
(`sweep::blend::arms::corner_chart`), so on a square corner its three arcs are two meridians and
the equator, and on a leaning one the third arc is no coordinate line and the ball is read there in
a pose (`topo::injective::present_posed`). Nothing here shows that the pose is at fault.

## Next

Ask the faces two by two to find the pair, then trace the reading that declines.
