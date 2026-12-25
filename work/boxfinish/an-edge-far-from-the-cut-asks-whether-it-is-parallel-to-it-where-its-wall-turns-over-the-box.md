---
id: an-edge-far-from-the-cut-asks-whether-it-is-parallel-to-it-where-its-wall-turns-over-the-box
kind: issue
title: A second split reads whether a line is parallel to a face (EdgeFacePose::AxisParallel) where a wall that is parallel at the nominal turns over the box, and stays open though the split answers
status: closed
opened: 2026-12-24
priority: P1
cost: M
closed: 2026-12-25
pr: 10738
---

Found by the certification draws (`probe/leaf-draws` on
`boxfinish/probe-section-line-leaf-draws` at 622e7de6d9, never merge) once the
split stopped ordering its crossings (`a-second-cuts-crossings-that-tie-are-ordered-by-rounding-at-f64-so-its-box-parts-from-it`):
these draws used to refuse in the first split's join. A draw is named
`<seed> #<index>`.

**What happens.** Seven draws end open on `EdgeFacePose::AxisParallel`
(`crates/geom-brep/src/curve_face/pose.rs`, `axis_drift`) in the second split,
at eps 1e-9: 1 #74, 1 #144, 2 #129, 3 #140, 3 #201, 3 #242, 3 #398. The
operations succeed over the box; the escalation alone leaves the leaf open.

**One pose.** All seven are one shape: an upright rectangular block, one corner
of its outline sliding along x, cut level, and the lower piece cut by a plane
square to x. The wall that ends at the moving corner is parallel to that plane
at the nominal and turns with the parameter. A line of it moves off parallel by
the half-width, against a zero band of 1e-9, on both sides of zero, so no
smaller box decides it until it is about a band wide.

**Why it may be no question (argued, not traced).** The wall stands about a
third of the block off the plane, so parallel or not, no line of it meets the
plane inside the block. The reader that asks, and what it does with the
answer, is not traced.

**Pose, the narrowest box: 3 #201** (half-width 1.5e-6).

**Done** when 3 #201 certifies.

**Closed, cured on main** (2026-12-25). 3 #201 certifies on 5242221e5ad, and so do the other six. PR
10738 (a line against a plane is read by its two ends first) closed the question: over 1,197 draws, 52
leaves open on it at its first parent and none at its merge. The seven then stopped earlier, in the first
split (`SplitOrderRead::OrderU`), which today's main no longer does. PR 10682 is the likely cause and was
not run alone.
