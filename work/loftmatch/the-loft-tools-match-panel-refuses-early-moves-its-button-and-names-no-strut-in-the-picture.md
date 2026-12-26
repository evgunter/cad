---
id: the-loft-tools-match-panel-refuses-early-moves-its-button-and-names-no-strut-in-the-picture
kind: issue
title: the loft tool's match panel shows a refusal before anything is wrong, moves its commit as struts are picked, and names no strut in the picture
status: open
opened: 2026-12-25
priority: P3
---

## Finding

Four things about the loft tool's panel while points are picked
(`matching_ui` and `struts_ui`, `crates/viewer/src/pane/loft.rs`), found in
the running app at PR 11021:

- **A refusal stands before anything is wrong.** From the first whole strut to
  the last, the kernel's refusal (a vertex with no strut) stands under the
  rows, though the person is only not finished.
- **The commit button moves down as struts are picked.** The rows are above
  it, and with three sections each strut takes two or three lines.
- **Nothing in the picture says which strut is which.** The rows say "strut 3"
  and so do the refusals, and the picture lights a strut only once its row is
  pressed.
- **A wrapped loft that is refused for its body shows no struts.** With the
  sections in one plane, say, the match is decided and the body is not built.
  `Lofted::struts` goes with the body, so the tool has nothing to draw. The
  struts of "In order" are drawn there.

## What closing it takes

A quiet tone, or the count of the corners still without a strut, until every
corner has one; the commit and the refusal where the list does not push them
(above it, or the list in a part that scrolls); and the strut's number at its
line in the picture, or the strut lit while its row is under the pointer.
