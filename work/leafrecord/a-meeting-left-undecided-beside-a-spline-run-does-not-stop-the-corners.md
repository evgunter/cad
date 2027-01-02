---
id: a-meeting-left-undecided-beside-a-spline-run-does-not-stop-the-corners
kind: issue
title: On a run of one spline, a meeting beside it that no reading placed does not stop the corners from being asked
status: open
opened: 2026-12-27
priority: P3
cost: E
---

**Found** by the review of PR 11811 (MINOR 2). Main does the same.

`touch_arc::reads` asks the pass's list first, whether a touch on it holds the point. On a run only a spline lists anything beside it, so only there can the list hold a meeting that no reading placed. `holding` then refuses, and the refusal is dropped: the carriers of two splines are met over the edges' own spans again, `about` answers `About::Along` without looking at `Meetings::beside` or `Meetings::undecided`, and the corners are read.

**What it costs.** Nothing known. A wrong answer needs a face whose boundary nearly touches itself at the piece's middle, and no sound body is known to have one there. No drawn row has a run of two spline edges through `region_meeting`.

**The fixture**: two spans, 0 to 0.7 and 0.3 to 1, of one cubic, with an undecided meeting listed beside the run (`probe/11811/src/bin/rows.rs`, commit e2bf6aba29 on `review/a-cut-in-doubt`). The corners are asked.

**Done when** such a meeting refuses, or it is shown that it cannot matter, and a drawn row has a run of two spline edges.
