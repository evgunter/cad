---
id: two-corners-at-a-vertex-alone-each-concede-their-curves-end-off-it
kind: issue
title: Two corners at a vertex shared alone each concede ε between their curve's end and the vertex, so the pair may cross by twice it
status: open
opened: 2026-12-28
priority: P1
---

## Finding

`crates/topo/README.md` ("A side is read at the order of contact") holds the shared vertex's error within ε once for the pair. A corner with a curved edge is read as a quadrant (`present_quadrant`, `crates/topo/src/injective.rs`) that stands at the stored vertex. Its curve may start anywhere within ε of there: `leaves_line` concedes it where it asks `on_vertex`. The two quadrants then share the one point exactly, so no separator sees how far the two curves' ends lie past each other.

**The pair.** Two sectors of the plane `z = 0` about the vertex `V = (0, 0)`:

- The first is between the `x` axis and an arc of a unit circle that leaves `V` at 80° and bends into it.
- The second is between an arc that leaves at 80° + `gap` and bends into it, and the line at 160°.

Each arc is moved `over` toward the other sector, square to itself. The plane through `V` and the middle of the gap, square to `z = 0`, parts the two unmoved. Moved, the sectors overlap beside `V`.

| `gap` (rad) | 0.4 ε each | 0.6 ε each | 0.9 ε each | 1.1 ε each |
|---|---|---|---|---|
| 0.8, 0.5, 0.3 | certified | **certified** | **certified** | refused |

Asked by `departure`, at ε 1e-9, in cells of half width 0.01 and 0.001, which answer alike. It is so at 796708a3fed, the head of PR 12028, which holds two faces' images to one ε: its spread reads the zeros a separator is given, and here both are `V`.

No body is known that has two of its curves off one vertex so.

## Fix

Read how far each curve's end lies past the vertex toward the other face, and decide the sum within ε once, as `TiedSide::short` does at a tied vertex. It wants a row that refuses 0.6 ε of each together and parts either alone at 0.9 ε, and a count of the bodies newly refused at three ε.

It is a measured case of the class that `three-readings-concede-a-depth-beside-the-gap-they-allow` holds, a row that PR 12028 opens.
