---
id: a-file-dropped-on-the-browser-page-is-swallowed
kind: issue
title: A file dropped on the browser build does nothing and says nothing
status: closed
opened: 2026-12-22
priority: P3
cost: E
branch: ux/narrow-window
pr: 10166
closed: 2026-12-23
---


## Finding

Dropping a `.pncad` file on the browser build's page does nothing and
says nothing: eframe takes the drop, and nothing in `crates/viewer/src`
reads `egui::RawInput::dropped_files`. The page has shown no sign that a
drop is not a way in. Found by the review of PR 9804.

## What would close it

A drop is **Open…** by another door. `ViewerApp::file_chosen`
(`crates/viewer/src/app/page.rs`) takes a `page::HandedFile` from the
chooser, so a dropped file handed to it is read once, asked about where
it would lose work, and refused in the same words when damaged. The
desktop is given a path by the same event, which is `SessionOp::Open`'s.

## Closed (2026-12-23)

PR 10166. A file dropped on the page or on the window opens as Open… opens one, asked about where work would be lost.
