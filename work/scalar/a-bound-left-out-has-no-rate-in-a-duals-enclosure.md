---
id: a-bound-left-out-has-no-rate-in-a-duals-enclosure
kind: issue
title: A bound that a rule leaves out has no rate in a dual's enclosure
status: open
opened: 2027-01-02
priority: P3
cost: M
---

`Real::left_out` holds a remainder that its caller has bounded and cannot
evaluate (`crates/geom-core/src/real.rs`). An enclosure answers `[−b, b]`. A
dual over an enclosure answers that beside a zero tangent
(`crates/geom-core/src/dual.rs`), so its value's enclosure holds the truth and
its rate's holds only the rule's own rate. The door says so and gives as
reason that a tangent certifies nothing. Its type's text says another thing:
`Dual<Interval>` is there for enclosures of derivatives (DUAL-DESIGN DL1), and
the head of `dual.rs` calls them certified.

**What leaves it out.** Every caller whose remainder moves with a parameter.
One is measured: a spheroid's face whose edge is no section of its spheroid by
part of the band (`Stretch::slack`,
`crates/geom-brep/src/props/curved/spheroid/carried.rs`). The review of PR
12425 found six rates in some 4,000 outside their enclosure, by up to 3e-11 of
the face's size at ε = 1e-9. Those six were of a meridian read about a plane
that was not its own, and that PR cures them: none of some 14,000 stands
outside after it. What is left is the strip's own rate, of an edge that is no
plane section of its spheroid beside the parameter's value, as a parallel
stated as a circle whose plane leans. No face was found that shows it.

**No bound falls out of the callers today.** A bound on a remainder says
nothing of its rate. The band bounds how far an edge stands off, and not how
fast that changes with the parameter, which has to be read off the edge's own
tangent.

Nothing reads such a rate as certain: the pruning that would (ERROR-DESIGN E7)
is not built.

**True when done.** A rate's enclosure holds the truth where a remainder
moves, by a door that takes the rate's bound beside the value's, or the type
says at each place what it leaves out.
