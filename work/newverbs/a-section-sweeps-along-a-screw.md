---
id: a-section-sweeps-along-a-screw
kind: unit
title: A section sweeps along a screw into a body whose walls know their screw
status: closed
opened: 2026-12-24
closed: 2026-12-26
parent: a-thread-cannot-be-authored
priority: P0
cost: H
branch: newverbs/screw-sweep
pr: 10374
---

`crates/sweep/README.md` `[sweep.screw]`, the first unit: a door that sweeps
a section along an axis, with a climb for each turn, a number of turns and
the section's stance, and closes it with two flat ends square to the axis.

- **The wall is an `Approx`** that carries the screw and the curve that it
  moves, certified within ε for one turn, with the rest shown congruent.
  The prototype asserted this, so it is the unit's real work.
- **At every scalar** that has certification rights, and not at `f64` alone.
- **What is known is used**: volume from the flat section, the rims at the
  square ends, one turn's proof for all, and whether two turns meet, which
  is whether the section meets itself.
- **A screw that takes the general route is reported**, in the first
  commits. Every such place in the prototype gave the right answer, seconds
  to minutes late, and was found only by timing.

The prototype is `newverbs/screw-prototype` at 56d907ee9
(`prototypes/screw/results/`). Its measured target: a 20-turn M6 rod builds
in 0.26 s and finishes in 0.45 s, at each of 24 start angles.

**Review: dual, letter H.** Everything on threads stands on what this wall
stores and claims.
