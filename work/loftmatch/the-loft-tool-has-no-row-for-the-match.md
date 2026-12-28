---
id: the-loft-tool-has-no-row-for-the-match
kind: issue
title: the viewer's Loft tool has nowhere to state or show which point of one section joins which of the next
status: parked
opened: 2026-12-22
priority: P1
cost: M
blocked_on: [a-loft-between-a-rectangle-and-a-circle-refuses]
---


Once a loft carries its match, the Loft tool needs a Match row.

- It is filled in before Commit, shown and editable: `in_order` where
  that builds (Ev, PR 9154), otherwise `wrap` where that builds,
  otherwise empty, with the refusal's account.
- For `struts` the author picks one point per section, a vertex or a
  point on a side. The struts are drawn in the preview.
- The words are the author's: "In order", "Wrap" with "join the sides
  that face the same way" beside it, and "Match points".

`crates/viewer` is shared with UX and its siblings; announce it on the
UX log.
