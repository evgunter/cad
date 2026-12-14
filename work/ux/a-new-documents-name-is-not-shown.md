---
id: a-new-documents-name-is-not-shown
kind: issue
title: the name typed into New… is not shown; the toolbar says untitled until the document is saved
status: dispatched
opened: 2026-12-10
priority: P2
cost: E
branch: ux/chrome-tail
---

## Finding

`New…` asks for a `document name`; typing `plate` and
`Create document` leaves the toolbar reading `untitled`, because the
toolbar's name is the saved path's stem or `UNTITLED`
(`crates/viewer/src/app.rs:3244`–`3256`). The name the form asked for
is not where the person looks for it. Show it (and offer it as the
Save As stem), or stop asking for it at New.
