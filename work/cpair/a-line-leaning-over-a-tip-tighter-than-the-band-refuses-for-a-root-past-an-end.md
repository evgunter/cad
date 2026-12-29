---
id: a-line-leaning-over-a-tip-tighter-than-the-band-refuses-for-a-root-past-an-end
kind: issue
title: A line that leans over the tip of an ellipse a few bands wide refuses for a root past a span's end that no end is shown to answer for
status: open
opened: 2026-12-24
priority: P3
cost: M
---

A needless refusal, and never a wrong answer. Main refuses more of these.

`crates/geom-brep/src/curve_pair/pose.rs`, "A root past a span's end": a root past
an end is dropped where the ends are shown to answer for it. The way out to it is
bounded in one of two ways: the line's lean moves its height over the conic by no
more than the zero, or the conic bends gently, `κ(e + g + z) ≤ 1`. An ellipse whose
tip is rounder than that, under a line that leans by more, has neither. The root is
read through its window, and the pair refuses
(`SpanRead::PastReachStraddle`).

**Why the bend is asked.** At such a tip a line's end can lie within the escalation
of one branch while the walk to the root passes it on the other, farther off. The
end answers for the first and says nothing of the second. In a search the second
stood past the escalation in 1,182 of some 57,000 poses with a tight tip, and in
none of 46,889 with a gentle one.

**How many, measured** on a review's draws of a line and an ellipse (45,000 pairs
in both orders, sizes from 30 nm): 28 of 90,000 reads that answered before the bend
was asked refuse, on ellipses under `11 µm` long with tips of `0.1` to `9.4 ε`.

**Closes when** an end's reading says which branch it met, and that is the walk's;
or when such a conic is refused as one the band reads as a segment.
