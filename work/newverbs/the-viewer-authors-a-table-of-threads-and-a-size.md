---
id: the-viewer-authors-a-table-of-threads-and-a-size
kind: issue
title: The viewer shows a table of threads and a thread's size, and authors neither
status: closed
opened: 2026-12-27
priority: P2
cost: M
closed: 2027-01-02
pr: 12543
branch: newverbs/viewer-thread-sizes
---

The variables pane draws one line for each table of threads and for each
size: the size's name in the table, or its written lengths, and the
diameter and pitch it gives, or why it gives none
(`crates/viewer/src/props.rs`, `threads_rows`). It has no control for
either. A person who opens a document with an M6 screw cannot make it M8
there, and a formula field takes `screw.pitch` only once a size exists.

What it wants:

- a choice among the rows of the size's table, which writes one
  `DefineVar` of the size, and a field each for a written diameter and
  pitch;
- a way to declare the coarse table and a size of it;
- a table's rows shown, with its source.
