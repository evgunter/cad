---
id: a-bound-left-out-has-no-rate-in-a-duals-enclosure
kind: issue
title: A bound that a rule leaves out has no rate in a dual's enclosure
status: closed
opened: 2027-01-02
priority: P1
cost: M
closed: 2027-01-02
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
One is measured: a spheroid's face with an edge off its spheroid by part of
the band (`Stretch::slack`,
`crates/geom-brep/src/props/curved/spheroid/carried.rs`). Its value's enclosure
holds the truth and its rate's does not.

**The reproduction.** A cap of a spheroid of `a = 1` about the origin, its one
edge the parallel of `d = 0.3`, whose circle is raised `5e-10` along the axis,
at ε = 1e-9. The rate of its area in the ratio, by `curved_face_loops` at
`DualInterval`:

| `c/a` | truth | the enclosure | outside by |
|---|---|---|---|
| 0.01 | 0.0470495969254797 | [0.0470581786555080, 0.0470581786580376] | 8.6e-6, 2e-4 of the rate |
| 0.1 | 0.4612604301612163 | [0.4612605201414294, 0.4612605201418580] | 9.0e-8 |
| 1.5 | 2.6353058816241394 | [2.6353058817843260, 2.6353058817850505] | 1.6e-10 |

The truth is the area inside the feet of the edge
(`[geom-brep.face-anchored.strip]`), had by the strip's integral and by
Newton's foot with the area in closed form. Raised `1e-11`, a hundredth of ε,
the rate at 0.01 still misses by 1.7e-7. A section aslant shows it too, and so
does a flux: the same cap's at one to one, in the plane's `d`, by 1.5e-9. Over
300 drawn faces, most with an edge moved by up to 0.3 ε, 1,533 of 8,744 rate
enclosures miss. Where every edge is a plane section of its spheroid none of
some 40,000 does.

It is older than PR 12425, whose reviews found it: main reads the same numbers
for the parallel.

**A sphere's own face has it otherwise.** It charges nothing for the strip, so
there is no bound to leave out, and its *value* misses as well. The same cap on
a `Surface::Sphere` has its area in [4.39822971188411, 4.39822971188413] and
the truth is 4.39822971216686, 2.8e-10 outside. Its rate in the radius misses
by 2.8e-10 and in the plane's `d` by 1.9e-9. Which real such a face reads is
`work/nearpoint/a-sphere-face-whose-boundary-stands-off-its-sphere-has-two-readings.md`'s,
and a cure of this row alone leaves it.

**No bound falls out of the callers today.** A bound on a remainder says
nothing of its rate. The band bounds how far an edge stands off, and not how
fast that changes with the parameter, which has to be read off the edge's own
tangent.

Nothing reads such a rate as certain today: the pruning that would
(ERROR-DESIGN E7) is not built. It is P1 as a stated enclosure without the
truth, by an amount that is not small on a thin spheroid.

**True when done.** A rate's enclosure holds the truth where a remainder
moves, by a door that takes the rate's bound beside the value's, or the type
says at each place what it leaves out.

## The cure

`Real::left_out` takes what its remainder rests on (`RestsOn`): every number
that moves it, each with the most that it moves by for it, or said to be
unbounded. A dual over an enclosure reads its rate's enclosure off that. Every
caller names its list. A spheroid's strip (`Stretch::strip_rests`), its joins
and its mean stretch's tail are bounded, and a cone's ellipse arc is not
(`work/nearpoint/a-cones-ellipse-arc-has-no-rate-in-a-duals-enclosure.md`),
whose rate is the whole line until it is.
