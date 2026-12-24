---
id: the-clearance-tools-seats-are-narrower-than-the-other-tools
kind: issue
title: The clearance tool has no split-half chooser, and a seat whose body is not drawn lights no witness face
status: closed
opened: 2026-11-02
closed: 2026-12-24
priority: P3
cost: M
---

Disclosed by PR 6357 and placed here by its review.

- **No split-half chooser.** A body seat holding a split picked in the
  tree is refused at the commit (`Refusal::WrongNodeKind`), where every
  `Seats`-held seat offers the two halves (`create::half_rows`). The
  half is pickable as a face in the picture.
- **A seat whose body is not drawn lights no witness face**
  (`viewer::marks::witness` through `drawn_patch`): the body read is not
  the drawn one when a later operation consumed it.

Both follow from the tool holding its seats outside `Seats`
(`the-clearance-tool-copies-the-seat-machinery`).

## Closed (2026-12-24, tracker clean-up): merged into `the-clearance-tool-copies-the-seat-machinery`

The missing half chooser follows from the tool holding its seats outside `Seats`, which is that row's fix. The undrawn-seat point is a duplicate of `a-clearance-seat-on-an-undrawn-body-certifies-and-draws-a-leg-to-nothing`.
