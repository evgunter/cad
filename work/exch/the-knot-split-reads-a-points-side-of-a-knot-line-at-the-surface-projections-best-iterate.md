---
id: the-knot-split-reads-a-points-side-of-a-knot-line-at-the-surface-projections-best-iterate
kind: issue
title: knot_split's side_at takes a point's side of a crease from the surface projection's best iterate, which may lie on another sheet of the chart within the band
status: open
opened: 2026-12-24
priority: P3
cost: M
---

Found by `exch/printed-on-built`'s sweep for readers of `project().best`
as a nearest point (the review of PR 10536), 2026-12-24. Read from the
code, not reproduced.

`crates/step-import/src/knot_split.rs` `side_at` projects a boundary point
on the chart (`NurbsSurface::project`), takes the run's best iterate where it
lies within the band's escalation, and reads which side of the crease its
parameter is on. The run answers a stationary point by its least residual
along the chart, not the nearest one. Where two sheets of the chart pass
within the band of each other, the iterate can lie on the wrong one, and the
side is then the wrong one's.

**The other surface readers, and why they are not this:** `feet` takes the
iterates as evidence for a cut whose other side `clear_of` certifies;
`near`, in the same certificate, encloses the distance it then claims;
`ring_path/spline_wall.rs` `foot` is read against its point at the band
before anything is built on it; `spline_face.rs` `end_state` takes a foot
the band admits and encloses its state. The curve readers were all in
`step-import` and read `geom::NearestOn` now.

**What would close it:** the side read off a nearest point by proof, as
`geom::NearestOn` is for a curve, or a refusal where the chart's sheets lie
within the band of each other.
