---
id: a-joint-two-walls-share-is-not-known-to-be-one-number-over-a-box
kind: issue
title: Over a box a joint that two walls share is two enclosures, not one number, so at the least ε a smooth arc rim whose walls slide along it reads undecided
status: open
opened: 2026-12-25
priority: P3
cost: M
---

A stretch of an edge starts and ends at the same place for every curve read along it (`stretches`, `crates/geom-brep/src/contact.rs`), and a wall whose own joint is that number is read from the joint itself, exactly (`one_place`). Over a box two walls' equal joints are two equal enclosures, whose difference is an enclosure about zero, so neither is known to be the other. The wall is then read at its place by the map, which carries the rounding of a tangent and widens its forms.

**Measured** (2026-12-25), two walls that touch along an arc of 0.7 on four sub-arcs each, rising 0.2, one sliding along the arc by 0.2 as it goes and one by -0.2, the size `1 ± w`:

| ε | `w` = 0 | 1e-9 | 1e-6 | 1e-4 |
|---|---|---|---|---|
| 1e-9 | touch | touch | touch | undecided |
| 1.37e-12 | touch | undecided | undecided | undecided |

Read each from its own joint, the least ε gives a touch at `w` = 1e-9 too; every other cell is the same. Walls that do not slide read a touch to ±1e-4 at the least ε, and to ±1e-2 from their own joints. At the least ε the touch is undecided from `w` = 1.4e-12 on. At `f64` nothing is lost, and nothing reads a wrong class.

**Who meets it.** A document over a parameter box, at an ε a thousand times below the default, with a smooth arc rim. None is known.

**A cure**, not tried: ask the symbolic tier whether the two joints are one expression. Equal enclosures alone do not say so.
