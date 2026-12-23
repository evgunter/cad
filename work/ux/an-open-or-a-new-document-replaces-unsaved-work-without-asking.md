---
id: an-open-or-a-new-document-replaces-unsaved-work-without-asking
kind: issue
title: New…, and Open… on the desktop, replace a document with unsaved changes without asking
status: closed
opened: 2026-12-22
priority: P1
cost: E
branch: ux/ask-before-replacing
pr: 9887
closed: 2026-12-23
---


## Finding

The desktop's Open… and both builds' New… replace the open document at
once, whether or not anything holds its changes. `Control::Open` in
`ViewerApp::control_ui` (`crates/viewer/src/app.rs`) pushes
`SessionOp::Open` as soon as the dialog answers, and the New… form pushes
`SessionOp::NewDocument`. Closing the window asks nothing either.

**What that loses**, measured by the review of PR 9804
(`the_desktop_keeps_replaced_work_only_where_there_is_a_file`,
`crates/viewer/tests/web_files_review.rs`):

- A document **with a file** loses nothing it committed. Its folder's
  history holds every edit, so opening the file again and pressing Redo
  brings an unsaved edit back.
- A document **never saved** is gone: no Undo, no Redo and no file
  reaches it.
- What a live editor holds, and text a field refused, goes in both.

## What would close it

The question the browser build's Open… asks (`Floating::OpenFile`), before
the desktop's Open…, New… in both builds, and the window's close, asked
only where something would be lost for good. `ViewerApp::losses`
(`crates/viewer/src/loss.rs`) is the one function that says what; it has
yet to know that a file's folder keeps its unsaved commits. A browser
tab's close asks already.

## Closed

By PR 9887. Open…, New…, the part chooser's button, Reopen after a refused
save, and closing the window go through one gate (`app::leave`), which asks
only where something would be lost and names each loss. On the desktop a
change counts as kept only if opening the file now would bring it back by
Undo or Redo, which is asked of the disk each time. Quit from the macOS menu
is `quit-on-a-mac-may-close-the-window-without-asking`.
