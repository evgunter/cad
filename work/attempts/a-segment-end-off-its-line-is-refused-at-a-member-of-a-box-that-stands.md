---
id: a-segment-end-off-its-line-is-refused-at-a-member-of-a-box-that-stands
kind: issue
title: A segment end stored past the escalation off its line is refused at a member of a box that stands and says nothing
status: open
opened: 2026-12-29
priority: P2
---

**The site**: `InPlane::span` (`crates/geom-brep/src/curve_pair/plane.rs`). A
sketch segment holds its far end beside its line or arc. The end is asked whether
it stands past the escalation off the carrier's own (`MeetRead::EndOff`). Shown,
the pair is refused. Not shown, it stands, and an undecided reading is dropped.

**What a member shows.** A segment 1 m long with its end `d` past its line's, read
with one 5 m away, at a zero of 1e-12 and an escalation of 1e-11: at `d` = 9e-12
the pair answers, and at 1.1e-11 it is refused. The box of `d` from the one to the
other answers, with nothing undecided.

**No sound segment does this.** Such an end is one that its holder stored wrongly.
No path was found that stores one, and none was searched for.

**Why the reading is not simply kept.** Tried in PR 12178 and taken back. At
`Interval` an end and its carrier's come apart by the box's own width, so every
segment boxed wider than the band turned undecided
(`profile`'s `an_ellipse_arcs_pair_leaves_one_answer`).

**Done when** the box tells its width from an end that is off, or the end is held
as the carrier's own so that there is nothing to ask.
