---
id: an-edit-in-a-document-of-many-features-or-edges-takes-fifty-milliseconds
kind: issue
title: Investigate why an edit nothing slow reads still takes 40 to 60 ms in a document of many features, or beside a profile of many edges
status: open
opened: 2026-12-24
priority: P1
cost: M
---

## What a person sees

With PR 10305 an edit that nothing slow reads is drawn in 8 to 12 ms in a document of a few
features. It is not in two others (release build, 4 cores, single runs, so to about a factor of
two; from the control to the picture):

| Document | Extrude | Type a value | Rename | Undo | Add a profile |
|---|---|---|---|---|---|
| a plate with 64 holes, each its own feature | 60 to 143 ms | 49 | 46 to 50 | 39 to 41 | 42 to 48 |
| a prism of 400 edges with one hole | 40 to 56 | 122 to 147 | 31 to 40 | 25 to 31 | 25 to 40 |

A frame is 16 ms.

## Where it goes

Read off spans in one run of each, typing a value:

| | The plate | The prism |
|---|---|---|
| the run: walking nodes it reuses | 10 ms (198 of them) | under 1 ms |
| the run: the edited extrude | 3 ms | 4 ms |
| the run: the 400-edge profile, which it reuses | | 16 ms |
| the landing | 1.7 ms | 2.8 ms |
| the pick index | 4.5 ms | 4 ms |
| the frames themselves | the rest | the rest |

- **The plate's run is 10 ms with nothing to build** (a rename: 198 nodes reused, none built), so
  a reused node costs about 0.05 ms, and the walk grows with the document.
- **The prism's profile is reused, and it costs 10 to 16 ms to find that it may be**, in the run of
  every one of these edits (a rename: 9 nodes reused, none built, and 13 ms in this one).
- **The frames** of the plate are 16 to 20 ms where the picture changes.

- **A typed value in the prism is slower than its other edits**, mostly by about four frames of 30 to
  45 ms on the window's own thread while the run is out, where a rename has none over 16. Not
  explained. The offered variables' labels were suspected
  (`props.rs`, `offered_for`); making them cheap did not change it.

## What would help

A profile that no edit touched could be known to be the same without being read edge by edge, which
is the largest single piece. After it: a run that starts from what the edit touched, and not from
every node, and a frame whose cost does not follow the number of features.

## 2026-12-26: P1, to investigate and not yet to fix

Ev, in chat: raise it, phrased as "investigate this" rather than "fix
this", because a fix that turns out really complicated should be
deferred. It was P2, under the title "An edit nothing slow reads still takes 40 to 60 ms in a document of many features, or beside a profile of many edges". The cost is the investigation's (it was unpriced).

The row asks for the time to be measured again and traced to its cause,
and for the size of each cure to be known. Any fix named above is a
lead, and not the task.

- **A simple cure** is made, and closes this row.
- **A really complicated one is deferred**: what was found goes into a
  row of its own for the fix, which cites this section, and this row
  closes on it.
