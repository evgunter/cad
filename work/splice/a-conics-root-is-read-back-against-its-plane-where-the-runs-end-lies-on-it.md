---
id: a-conics-root-is-read-back-against-its-plane-where-the-runs-end-lies-on-it
kind: issue
title: Where a run's end lies on the plane, the end rule still reads the conic's root back against the plane it is a root of, so over a box that run is undecided
status: open
opened: 2026-12-23
priority: P2
cost: M
---


Left by `boxfinish/a-tubes-end-run-over-a-box`, which reads a run's end
before its root (`geom_brep::curve_face::carrier_distance::run_within_reading`),
so a run whose end is decided off the surface no longer asks its root's
own height. Where the end does not answer, the root is still read, by
evaluating the carrier at the root's enclosure against the surface the
root was solved on.

**The case that needs it (measured, a scratch row in `end_rule_rows`).**
A rim of radius `0.5 ± 1e-4`, turned an eighth of a turn about x, against
a plane through one of its own vertices for every member of the box, the
span starting at that vertex. `cross` refuses at `Interval` and at
`Sym<Interval>`: `curve_face_end_run_off` (neither end decided off) and
`curve_pair_span_end_chord` (the root's chord to the vertex) are both
undecided. It refuses alike with the radius boxed and the vertex on the
rim's seam, and with the rim's centre boxed. A run read on would join the
root to the vertex whatever its chord reads (C5's end rule), so the run is
the one to close.

**A direction (inferred, not built).** On a conic the height over a plane
is one harmonic, so the height at `θ` less the root's factors as
`2A·sin((θ − θ*)/2)·sin((θ + θ*)/2 − φ)`: a bound over the run from the
end's own height and the run's length, with the root's height never
formed, as `line_run_from_a_root` does for a line. It holds for a root
solved in closed form; a searched root's enclosure is still owed.

**No document found that needs it.** An upright pin of radius
`0.5 ± 1e-4` whose seam lies in a cube's face plane at every member was
driven on a merge with the leaf switch's deletion: its leaf refuses on
`curve_carrier_gap` and `curve_pair_pose_one_curve`, and logs no run.
