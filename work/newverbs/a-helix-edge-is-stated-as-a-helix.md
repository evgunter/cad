---
id: a-helix-edge-is-stated-as-a-helix
kind: issue
title: The edge between a thread's flank and its crest is a spline, and has no form of its own
status: open
opened: 2026-12-27
priority: P1
cost: X
points: 20
design: true
---

The edge between a thread's flank and its crest is a helix. It is stored as a
column of the flank's fit, a spline of about 24 spans a turn within 5e-10 of
the helix at a tolerance of 1e-9. On the crest's cylinder its image is the
straight line that a helix unrolls to, and `Pcurve::Harmonic` can state that,
but it is stored as `Pcurve::Projected`.

What that costs, on M6 x 1 at 20 turns and 1e-9 in a release build, against
the same thread with every wall a fit: 0.2 s to validate becomes 0.43 s, and
3 ms for the volume becomes 0.1 s. The volume's own bracket is up to 1e-6 of it
wide, against 2e-8. The volume already reads the image as a straight line with
a pad (`props::quad::helix_edge`); the width left is that pad, which is how
far the fit strays, over every turn. A finish asks some 1100 questions more
for each turn, where a thread of fits asks no more for eleven turns than for
one.

**The edge is cut every half turn, and that is where a cut can be refused.**
Each cut leaves four vertices at one height, and a plane or a tool's end within
some ten tolerances of that height is refused
(`Coincide::ThreadVertexOnFace`), where a thread of fits alone is cut. The
cuts stand off the round parts of a turn (`ScrewSeam::FIRST_CUT` in
`crates/sweep/src/screw.rs`). An edge that needs no cuts takes the refusal
away with them.

What else reads the image and is told `Projected`:

- `chart_region::glued_pair_overlap` refuses it as `NonPlanarTrim`
  (`work/newverbs/two-faces-on-one-cylinder-are-read-at-each-whole-turn-between-them.md`);
- `geom_brep::projected` counts periods for each edge and refuses more than
  one and a half (`AzimuthPeriodExceeded`), which is why the edge is cut at
  every half turn.

**What comes out again once the edge is a helix in one piece**:

- `ScrewSeam::ByHalfTurns`, `ScrewSeam::FIRST_CUT`, `half_turns` and `cut_at`
  in the sweep, and the tests on where the cuts stand;
- `VertexFaceRead::AlongThread`, `Coincide::ThreadVertexOnFace` with its
  lever, and `a_threads_vertex_is_told` in the boolean;
- the pad of `TrimEdgeQ::of_helix` with `ScrewNet::helix`, and the recognizer
  `props::quad_lane::helix_edge`;
- the names `[LateralEdge, SubArc(q)]` and `[LateralEdge, SubArcJoint(q)]`.

**The names are the cost.** A saved selection of an edge beside a crest was
made by `[LateralEdge]` before the edge was cut, and by a piece since. It
changes a second time then, so the pieces' names need a way to the whole.

What stays: a side that runs along the axis is a cylinder (`Stood::round`), its
rims are arcs, and an edge is charged its own stretch of its carrier's length.

**This is a design question, to be weighed before anyone builds it.** A curve
that is a helix exactly is a new kind of `Curve3`, and every reader of a curve
has to say what it does with one: 93 files name `Curve3::Spiric`, the last
kind that was added. The other way is to keep the spline as the carrier and
let the pcurve state the straight line with a certified distance, as the
volume does privately, which a finished body cannot say today.
