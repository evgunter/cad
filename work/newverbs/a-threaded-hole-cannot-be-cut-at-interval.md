---
id: a-threaded-hole-cannot-be-cut-at-interval
kind: issue
title: A threaded hole cannot be cut at Interval, so no clearance of a tapped part is answered
status: open
opened: 2027-01-02
priority: P1
cost: M
---

A document's `clearance` is swept at `Interval`, so every node it reads is
built there too (`wire_clearance`, `crates/editor-core/src/eval/wire.rs`). A
tapped part is not: its cut refuses, and the claim with it.

**What was run** (main at `5f803b0296d`, ε 1e-9): a blank of 5 mm radius and
1.25 mm height, revolved, less an M6 × 1 thread of three turns on its axis; a
bolt in it; and `clearance(nut, bolt)` at least 0.02 mm, at least 0.03 mm, and at
most 0.06 mm. In each of four poses, in 3 to 4 s, the `Subtract` refuses:

> the Boolean cannot build the section where the first operand's plane face
> meets the second operand's approximated spline face: the section of a plane
> and a spline surface is read by marching it, which the `interval` scalar does
> not do. Recourse: run the operation at `f64`

At `f64` the cut builds and the claim answers `NeedsCertifyingLane`, so there
is no way round for the person who asked.

**Where it arises**: `SectionError::NoMarch`. The plane is square to the axis,
so `screw_stand` has an answer from the wall's flat section
(`crates/geom-brep/src/pair_section/spline_implicit.rs`, its `match
screw_stand`), and the known row is still asked for a march's lane, which
`Interval` has none of. Whether the row needs anything of the march that an
enclosure cannot give was not read.

A hole tapped by a tool that leans takes the general route, and is another
question.

## Done when

The nut above is cut at `Interval` from its section, with no march, and its
clearance to the bolt is swept.
