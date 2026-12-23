---
id: the-profile-on-a-face-form-and-a-tool-read-one-click-together
kind: issue
title: the profile-on-a-face form is no tool, so it can be open beside one and one click feeds both; and opening a tool drops a held draft without a word
status: closed
opened: 2026-12-22
priority: P1
cost: M
refs: [the-properties-pane-edits-a-tool-and-a-node-at-once]
branch: ux/one-reader
pr: 9815
closed: 2026-12-23
---

## Finding

`Tools` holds one open tool, because "with two open, one click fills a
seat in each" (`crates/viewer/src/tools.rs`, module docs). The form that
draws a profile on a face is a flag outside it, `Drafts::on_face_open`:

- `open_on_face` (`pane/create.rs` 2099) closes no tool, and
  `Tools::open` (`tools.rs` 713) does not close the form;
- `open_tool_ui` draws both, and one face click reaches both, through
  `Tools::feed` and `Drafts::selection_landed`.

A second defect at the same doors: `Tools::open`, `open_repick`,
`open_placement` and `open_assertion` replace an open placement editor,
its held change with it, and say nothing. The profile editor says when its
draft is let go (`DropWhy::SelectionLeft`).

Found by two designers weighing
`the-properties-pane-edits-a-tool-and-a-node-at-once`, read from the code
and not driven. It is a defect whichever way that PR (9782) is answered.

## Owed

- The form is a `ToolKind`, so opening it closes a tool and opening a tool
  closes it.
- One leaving rule for every editor that can hold an unlanded change: it
  is let go and said, in the profile editor's words.
- The Place tool's way out reads **Close**: its landed mates stay, so
  **Cancel** says something untrue.
