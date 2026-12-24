---
id: committing-a-blend-with-no-edges-is-silent
kind: issue
title: committing a blend with no edges picked does nothing and says nothing
status: closed
opened: 2026-10-31
closed: 2026-12-24
priority: P2
---

## Finding

Found driving the viewer (2026-11-01; Ev: P2). With the blend tool open and `no edges picked yet`, **Commit blend** adds no node and puts nothing on the status line. A pick that missed its edge (it hit a face) then reads as a commit that did nothing. The commit should refuse in words, or be disabled with the reason on hover, as the other forms are.

```text
click "Blend edges"
click "Blend tool…"
vclick 0.79 0.52
settle
click "Commit blend"
settle
dump
```

## Closed (2026-12-24, tracker clean-up): fixed

With no edge held the commit is disabled and says why, on its hover and in plain view under the row. `SeatError::NoEdges` is a `CommitFault::Seat`, which withholds the commit (`CommitFault::withholds`, `crates/viewer/src/drafts.rs`), and the blend panel draws its commit through `tool_commit_row` and so through `withheld_commit_row` (`crates/viewer/src/pane/create.rs`).
