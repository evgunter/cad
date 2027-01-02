---
id: a-meeting-that-refuses-after-placing-a-point-reads-as-no-run
kind: issue
title: A meeting that refuses after it placed a point inside both edges is read as one that shares no run
status: open
opened: 2026-12-27
priority: P3
cost: M
---

`meetings_of` (`crates/topo/src/census/curved.rs`) reads
`geom_brep::curve_pair::meet` for the census. Where the meeting refuses but had
already placed a point inside both edges, it answers `Some((found, false))`:
the point, and that the reading did not settle. `interior_meeting` drops the
second half. So a reader of `Interior::overlap` alone (`census::shared_edge_run`,
`lines_meeting`) takes `false`, "no run", from a reading that did not decide it.

**Seen.** At `e5a37d661cb`, on `boxfinish/a-bound-is-read-at-its-number`, 500,000
drawn pairs over a box answered this way 163 times: 33 of 400,000 pairs of
lines, 1 of 60,000 pairs of arcs, 129 of 40,000 of a line and an arc. **No member
of any of them answered otherwise**, so no wrong answer is known.

**Why no leaf certifies on it, by reading.** `meet_or_apart_unlogged` keeps a
refused meeting's escalations on the log, since its fault stands open, and a
leaf with an escalation on the log splits. No drive was run to show it.

**What it would take.** `Interior::overlap` as one of three answers (a run, a
point, or a run left open with its escalation), so that no reader can take the
third for "no".
