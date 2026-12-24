---
id: a-refused-axis-behind-a-body-is-hidden-while-its-hover-answers
kind: issue
title: while a revolve's axis is picked, an axis the profile cannot turn about is hidden by a body in front of it, and its hover still answers there
status: open
opened: 2026-12-24
priority: P3
cost: M
refs: [10292]
---

While **Revolve…** or **Re-pick…** asks for a line, the lines on offer are
drawn through whatever is in front of them. An axis that the profile cannot
turn about is not: it goes into the committed profiles' lane
(`crates/viewer/src/pane/viewport.rs`, `Composed::with_axis`:
`self.edges.profiles.extend(&axis.refused)`), which a body in front hides.
`axispick::under` answers through a body either way, so the pointer over the
body is told "not the y axis of Profile 1: …" about a line that is not to be
seen. Found in the review of PR 10292, in a picture for the drawing and by
reading for the hover.

**The fix is a lane of its own**, in the profile's colour and dashed as now,
seen through a body as the offered lines are. The lanes are an exhaustive
enum (`crates/viewer/src/marks.rs`, `EdgeLane`), so it is a small arm in
each of about eight places: the field, its reader, its tint and style in
`crates/viewer/src/gpu.rs`, the draw order and the probes.

**Done when** a refused axis with a body in front of it is drawn wherever its
hover answers.
