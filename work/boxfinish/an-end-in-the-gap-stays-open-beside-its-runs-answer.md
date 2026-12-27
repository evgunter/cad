---
id: an-end-in-the-gap-stays-open-beside-its-runs-answer
kind: issue
title: An end in the band's gap leaves its question open beside the answer that the run's pieces give
status: open
opened: 2026-12-27
priority: P2
cost: M
refs: [an-ends-run-is-left-open-over-a-box-whose-members-all-close]
---

**Found** by the review of PR 11908, by its own draws.

The end rule reads whether either end of a run is off the surface, one question
(`EndRunRead::Off`), and then the run on its pieces (`EndRunRead::Throughout`):
`crates/geom-brep/src/curve_face/carrier_distance.rs`, `ends_then`. An end in the band's gap leaves the
first undecided, and the pieces may then certify the run, a closer reading than the end's own. Its
question stays open beside that answer, by design ("the end's escalation stays on the record beside
that answer", `run_within_reading`), so over a box the leaf stays open on a question that it has
answered.

**How often.** 294 definite answers of 60,000 drawn boxes over `Interval`, two readers each, at
ε = 1e-9; 1 of 553 at `Sym<Interval>`, the drive's scalar. The curves were lines, circles, ellipses,
splines and spirics, the walls planes, cylinders, spheres, cones and tori.

Not known: whether a smaller box decides it, whether the members leave it open too, and whether a
document meets one.

**What to settle first**: whether the answer rests on the end's question. The pieces that certify the run hold
the end, so `On` says the end is not off, and the ends' question may then be part of the run's, as
`between`'s ends are.

**Closes when** a run that its pieces certify leaves nothing open, or the row says what the answer rests on.
