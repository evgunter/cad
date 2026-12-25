---
id: the-curve-pair-conic-arms-refuse-a-run-along-a-short-arc
kind: issue
title: the curve-pair table's conic arms refuse a short arc lying within the zero of a longer one that goes on to leave it
status: open
opened: 2026-12-24
priority: P3
cost: M
---

`geom_brep::curve_pair::meet` reads a run along a short line that a longer
line lies on and then leaves (`beside`, `Pose::Run`,
`crates/geom-brep/src/curve_pair/pose.rs`). Its conic arms do not: one
curve is asked of the circles whole (`Pose::Coincident`), so two circles
that part anywhere are never one, however long the stretch they share.

**What it costs.** A refusal, and never a silent answer in what was
tried, at ε = 1e-9: 330 poses of an arc of a unit circle, 0.002, 0.01 and
0.05 rad long, against an arc a radian long of a circle moved by 3ε to
400ε, of one touching it with a radius larger by 100ε and by 10⁴ε, or of
one tilted by 15ε to 400ε, the place where the circles cross or touch put from 40ε
inside the short arc to 9ε before its start, in both orders. In 242 of
them the short arc lies within ε of the other circle all along, and in
55 more in the band's gap. Every one of those escalates or refuses. The
33 whose short arc leaves by more than 10ε read a meeting, rightly. A
line beside a short arc of a large circle (sagitta 0.2ε, radius 1 to
10⁴) refuses too.

The rule of two curves (`crates/geom-brep/README.md`, "Two curves") says
that a meeting is a point or a longer run, so the answer owed is the run.
For two lines the distance over the overlap is bounded by its values at
the overlap's two ends. The conics need a bound of their own over an arc.

Its neighbour, two arcs of *one* circle that overlap by 12ε to 20ε, is
`two-arcs-of-one-circle-sharing-a-short-run-read-as-not-meeting`.
