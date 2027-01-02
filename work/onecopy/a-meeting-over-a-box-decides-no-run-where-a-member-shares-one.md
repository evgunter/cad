---
id: a-meeting-over-a-box-decides-no-run-where-a-member-shares-one
kind: issue
title: the curve-pair table decides over a box that two lines cross or miss where a member of it shares a run
status: closed
opened: 2026-12-24
priority: P2
cost: M
closed: 2026-12-26
pr: 11827
---

Found by the review of PR 10826 and measured again there. It was so before
that PR.

**The hole.** `line_line` (`crates/geom-brep/src/curve_pair/pose.rs`) reads
two lines beside each other at their overlap's two ends. Over a box, an end's
offset that is within the zero at some members and past it at others is left
open, and held. If the tilt then decides a crossing, the held escalation is
passed over (`held.passed()`) and the pose is a crossing for the whole box.
`curve_pair::meet` then usually ends undecided, since it reads the ends
again. Not always: it can decide that the box holds no run. `meet_or_apart_unlogged`
(`crates/topo/src/census/curved.rs`) drops what a decided meeting left
undecided, so nothing says that a member answers otherwise.

**Measured.** 180,000 random pairs of moving segments, both orders, at three
ε: 79,191 of the 360,000 readings over a box decide whether there is a run,
and 12 of those have a member that decides otherwise. In each one looked at
the box decides that there is no run, and the member at the box's start shares
one.

**One of them**, at ε = 1e-9 (K = 10), each point given with how far it goes
over the box:

| | Place | Goes by |
| --- | --- | --- |
| first, start | `(-0.5853580153475979, -0.5544397805331172, -0.7717240863491166)` | 0 |
| first, stop | `(-0.5853580279826971, -0.5544397764262857, -0.771724148870525)` | 0 |
| second, start | `(-0.5853580258890904, -0.5544397776489776, -0.7717241388226382)` | `(-2.022414945107197e-10, 1.84427811139634e-11, 6.116817209596472e-10)` |
| second, stop | `(-0.5902281996325627, -0.552323789544417, -0.7958114162735936)` | `(1.229290588632099e-10, 1.7514727750798376e-9, 4.426226461321351e-10)` |

`census::curved::segments_meeting` reads no run over the box, in either
order, and a run at its start. `census::segment_fuzz::Moving` builds such a
pair, and `moving` draws them.

**What did not have it.** Whether two edges overlap
(`census::edges_overlap`) asked `pose::run_left_open` beside the pose, and was
undecided over such a box. The pose asks it itself now, and no caller does.

**To do.** Have the pose refuse, or keep the escalation, where
`run_left_open` says that a member may run. It changes what `pose` answers
over a box, so every reader of `meet` at a box is in reach, and the drives
split more leaves: measure that. The other places that pass an open distance
over (`passed()` in `curve_pair.rs`) rest on the same argument, and were not
looked at.

**Done when** no box of the draw above decides against a member, with that as
a row.
