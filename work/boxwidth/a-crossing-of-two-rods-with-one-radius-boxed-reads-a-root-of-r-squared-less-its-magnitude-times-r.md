---
id: a-crossing-of-two-rods-with-one-radius-boxed-reads-a-root-of-r-squared-less-its-magnitude-times-r
kind: issue
title: Two crossing rods with one radius boxed stop on a containment margin that is the root of r squared less |r| times r, which is zero for a positive r
status: open
opened: 2026-12-25
priority: P2
cost: M
---


**Measured** 2026-12-25 on main `dd5bc9d18e`, ε 1e-9, `Sym<Interval>`, a drive of one leaf. Two rods of
length 3 cross at right angles at their middles, one of radius 0.5 and the other of radius p = 0.3
boxed. It builds at `f64`. Over ±1e-3, − , ∩ and ∪ each stop first on `ContainRead::Edge`, `[0, 2.68e-5]`.
The shape report gives the margin as `√(p² − |p|·p)` times a constant. That is zero, since p is about 0.3.

**The tier cannot take the magnitude away**: `|p| = p` is a fact of the box and not of the form. The
circle verb stores its radius as it was decided and with no magnitude (PR 7686), so some reader takes
one again. Which one was not traced.

**What stands behind it.** Over ±1e-6 this reading is passed and the section of the two walls is
marched, which has no lane at this scalar
(`work/tier/param-box-certification-of-implicit-quantities.md`). So this cure alone certifies no
document of two rods of different radii.
