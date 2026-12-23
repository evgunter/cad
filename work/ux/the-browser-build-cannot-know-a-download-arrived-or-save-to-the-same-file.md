---
id: the-browser-build-cannot-know-a-download-arrived-or-save-to-the-same-file
kind: issue
title: The browser build cannot know a download arrived, and Save makes a new file each time
status: open
opened: 2026-12-22
priority: P2
cost: M
---


## Finding

The browser build hands a document over as a download
(`Browser::start_download`, `crates/viewer/src/app/page.rs`). The browser
says only that it took it: a download it then blocks, or one the person
cancels, looks the same to the page. So the page asks the person to look
before it lets go of a document whose only copy is a download
(`session::Kept::Handed`), and every **Save** makes another file in the
downloads folder rather than writing the one before it again.

## What would close it

`showSaveFilePicker`, where the browser has it: the person picks the
file, the write either lands or fails with a reason, and the handle it
answers lets **Save** write the same file again. The document is then
held by a file (`Kept::File`) with nothing to ask. Chromium has it and,
as far as this row knows, Firefox and Safari do not, so the download
stays for those; check that before building it.
