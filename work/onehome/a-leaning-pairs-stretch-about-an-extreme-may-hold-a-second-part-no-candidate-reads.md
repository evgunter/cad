---
id: a-leaning-pairs-stretch-about-an-extreme-may-hold-a-second-part-no-candidate-reads
kind: issue
title: A line that leans out of a conic's plane: a stretch about an extreme, and the first tilt branch, are read as one meeting without a proof that they hold one
status: open
opened: 2026-12-24
priority: P3
cost: M
---

Parted from
`a-level-root-past-a-span-on-a-shared-stretch-escalates-the-census` when that
closed. No pose is known.

## What is not proved

`crates/geom-brep/src/curve_pair/pose.rs`, "A slanted pair in one plane": a
stretch whose one candidate reads a meeting is read as one meeting. A second
part of the zero set on that stretch, with no root of its own, would be a second
meeting that no candidate names.

The module docs rule it out on a side arc ("No second part on a side arc"),
under definite crossings and the tilt's second branch, for `e/z ≥ 2.3247…`.
That leaves:

1. **The decisions taken exactly.** The margins carry rounding charges and
   levers, which move the ratio a little, by an amount not quantified.
2. **The first tilt branch**, where the lean over the overlap reads zero. The
   overlap can be far shorter than the conic, so the conic's size times the
   lean is not bounded by the escalation.
3. **A tighter band**, refused (`EdgePairPose::SlantTight`). Searches found two
   parts only at `A` of 1 to 4 escalations, always less than one apart.
4. **A stretch about an extreme**: a touch in the zero, or roots nearer each
   other than the escalation's depth. `R` is not monotone there.
5. **Floating point.** The floor and gap readings are separate.
6. **A lean below the zero** that turns over the arc, read as flat.

A lead: over a leaning pair the lean's turn matters only where the conic's
radius is a few zeros ("A root past a span's end"). The same bound on the bend
may close 2, 4 and 6.

**Closes when** each is proved, or refuses.
