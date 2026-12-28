---
id: an-ellipse-that-stops-in-a-kisss-arc-refuses-on-its-stretch
kind: issue
title: Two spans of which one is an ellipse's refuse on their stretch where one ends in the arc of their kiss
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by ATREST's `atrest/corner-in-a-touchs-arc` lane (2026-12-24), in a
survey of ends in a touch's arc.

Two coplanar curves kiss, one of them an ellipse, and one edge stops inside
the arc, where the two stand up to about `0.9ε` apart. `curve_pair::meet` of
the two spans then refuses on `MeetRead::Stretch` (`stretches`,
`crates/geom-brep/src/curve_pair.rs`). It holds two meetings, the end's and
the touch, the point halfway reads on both curves, and `joined_to_ends` did
not join them. With a line or a circle against a circle the end's meeting is
the only one listed, and `meet` answers.

**The poses.** A unit circle below its top, and an ellipse of `1.3` by `0.6`
standing on it, cut `3.6e-5` before the touch at ε 1e-9. The same holds with
an ellipse of `0.2` by `0.7`, with either curve cut, with two ellipses, and
against circles of `0.05` and `0.95`. Where one lies inside the other, not
every pose refuses.

**What it costs.** A refusal, never a wrong answer. `census::arc_interiors_meet`
cuts each edge at its meetings, so two faces that kiss there are left
undecided. The corner itself is read, since it asks the whole carriers
(`curve_pair::carriers_meet`) and not the spans. The overlap's closure and the
vertex passes answer.

**Closes when** each of those poses lists one meeting, the end's, and
`holds` in `crates/topo/src/census/arc_interiors/arc_end_rows.rs` asks for the
answer of every reader on every pair.
