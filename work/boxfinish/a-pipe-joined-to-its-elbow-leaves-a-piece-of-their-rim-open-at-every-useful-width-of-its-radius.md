---
id: a-pipe-joined-to-its-elbow-leaves-a-piece-of-their-rim-open-at-every-useful-width-of-its-radius
kind: issue
title: A pipe joined to its elbow by a union certifies over no useful box on their radius, though the same pipe swept does
status: open
opened: 2026-12-27
priority: P1
cost: M
---

**The document** is a round pipe that runs into a bend, its radius `r = 1 ± h`: a disc extruded by 2,
the same disc turned a quarter about an axis 3 away, and the union of the two. At `Sym<Interval>`,
ε 1e-9. It builds at `f64` with 6 faces and 10 edges.

| `h` | the union over the box |
|---|---|
| 1e-10 | nothing open, one leaf certifies |
| 5e-10 to 1e-8 | builds, four readings open |
| 1e-6 | builds, eleven open |
| 1e-4 | the elbow's own revolve refuses, on `ChartIncidence::Torus` [0, 3.0e-8]: `3·h²`, so a split settles it |

Drives over ±1e-8 and ±1e-6 certified no leaf of four.

**The same pipe made as one sweep certifies**: a disc swept along a line, a tangent quarter arc of
radius 3 and a line leaves nothing open at ±1e-6 and certifies in one leaf, and ±1e-4 in eight. A
bored pipe does too, ±1e-4 in eight. So does either on the reading of the touch that main has
(before PR 11740): their touch along the pipe's rim is no obstacle.

**What stays open in the union**, at every width from 5e-10:

- `CarrierTouchRead::PieceClear` (`crates/topo/src/boolean/carrier_touch.rs`), twice. Its enclosure
  runs from about `−8.66e-9 − 1.5·h` to −8.66e-9: a piece's least distance from the carrier, its
  reach taken off. At 5e-10 it lies wholly inside the band, and reads as final.
- `HalfAngleRead::BisectedSide` (`crates/geom-brep/src/half_angle.rs`), twice: a residual's side at a
  halving of a root's bracket, about `3·h` wide and holding zero, asked at the least band.

At 1e-6 `SeparatingRead::Apart` stands beside them seven times, linear in `h` too. Not read: who
asks each, and whether the answer rests on it.

**Closes when** a drive of the union over `r = 1 ± 1e-6` certifies whole in one leaf, or each reading
that has to stay open is named here with why.
