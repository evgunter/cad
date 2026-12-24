---
id: an-apple-wedge-a-hundred-metres-across-refuses-at-the-band-with-its-rests-asked
kind: issue
title: A wide apple cut to a wedge, a hundred metres across, refuses at the band in 2 of 16 poses with its edges' rests asked
status: open
opened: 2026-12-24
priority: P3
cost: M
---

Found by the review's second look at PR 10220, on `2445efaae3` at eps 1e-9
(`embed/rest-ask-review-ebeaf1`, `apple-wide` at size 100, 1 rad).

**The body.** One arc of bulge 5 with both ends on the axis, 100 m apart, and
its chord down the axis, revolved by 1 rad: a wedge of an apple's sheet.

**What is read.** With an edge's rest asked
(`crates/topo/src/clearance/part_distance.rs`, `ask_rest`) it refuses
`BandGap` in 2 of 16 poses. With none asked it is embedded in all 16.

**A wider wedge does it too.** Cut by 4 rad, the same body is embedded on main
and refuses in 1 of 3 poses with its rests asked (the review's last look at
PR 10220, on `2e0f670e86`).

**Not traced.** At smaller sizes the family embeds. **Why P3**: a body this
size with such a face is rare, and the rests are asked only at `f64`, where no
door builds a body by the question today.
