---
id: opening-a-document-slows-faster-than-it-grows
kind: issue
title: Opening a document slows faster than the document grows: 400 patterns take ten times as long as 100
status: open
opened: 2026-12-24
priority: P2
---

Seen in the review of PR 10401 (2026-12-24), in the real app through
`crates/viewer/examples/drive.rs`, at `opt-level = 1` with nothing else
building. The time is from the open to the picture.

| document | 100 | 400 | ratio |
|---|---|---|---|
| patterns | 2.1 s | 21 s | 10 |
| body copies | 1.4 s | 7.3 s | 5 |

Four times the document would be about 8 s and 6 s. Single runs, so to
about a factor of two: the patterns are the finding, and the copies may
be in step.

The cause is not traced. A frame of the same documents is in step with
their size (12.7 ms at 400 copies), so it is in what an open does once:
the parse and its load checks, the evaluation, the gather, the at-rest
checks, or the pick index. Time those stages first, at 100, 200 and 400,
and give each its own row if more than one is a square.
