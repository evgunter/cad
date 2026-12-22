---
id: an-open-or-a-new-document-replaces-unsaved-work-without-asking
kind: issue
title: New…, and Open… on the desktop, replace a document with unsaved changes without asking
status: open
opened: 2026-12-22
priority: P2
cost: E
---


## Finding

The desktop's Open… and both builds' New… replace the open document at
once, whether or not a file holds its changes. `Control::Open` in
`ViewerApp::control_ui` (`crates/viewer/src/app.rs:2822`) pushes
`SessionOp::Open` as soon as the dialog answers, and the New… form
(`crates/viewer/src/app.rs:2788`) pushes `SessionOp::NewDocument`. Nothing
says that the old document's changes go with it, and Undo does not bring
the old document back.

Closing the window, or the browser's tab, is the same loss and asks
nothing either.

The browser build's Open… does ask (`Floating::OpenFile`, drawn by
`ViewerApp::open_file_window` in `crates/viewer/src/app/page.rs`), when
`DocSession::unsaved` says no file holds the changes. The brief for that
unit said to ask "as the native build does"; the native build does not.

## What would close it

One question before any of the three doors, read from
`DocSession::unsaved`, which both builds already have. The window the
browser build draws can carry the desktop's Open… and New…; a tab's
close needs the browser's own `beforeunload` prompt, and a window's needs
eframe's close request.
