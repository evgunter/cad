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
the same thread with every wall a fit: 0.2 s to validate becomes some
2.5 s, and 3 ms for the volume becomes 1 to 2.5 s. The volume's own bracket is
3.5e-6 of it wide, against 2e-8. The volume already reads the image as a
straight line with a pad (`props::quad::helix_edge`); the width left is that
pad, which is how far the fit strays, over every turn.

What else reads the image and is told `Projected`:

- `chart_region::glued_pair_overlap` refuses it as `NonPlanarTrim`
  (`work/newverbs/two-faces-on-one-cylinder-are-read-at-each-whole-turn-between-them.md`);
- `geom_brep::projected` counts periods for each edge and refuses more than
  one and a half (`AzimuthPeriodExceeded`), which is why the edge is cut at
  every half turn.

**This is a design question, to be weighed before anyone builds it.** A curve
that is a helix exactly is a new kind of `Curve3`, and every reader of a curve
has to say what it does with one: 93 files name `Curve3::Spiric`, the last
kind that was added. The other way is to keep the spline as the carrier and
let the pcurve state the straight line with a certified distance, as the
volume does privately, which a finished body cannot say today.
