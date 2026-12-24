---
id: a-count-in-a-form-cuts-its-fraction
kind: issue
title: 2.5 typed in a form's own count field reads as 2 and says nothing
status: closed
opened: 2026-12-23
priority: P3
cost: E
branch: ux/easy-said
closed: 2026-12-24
pr: 10235
---


## Finding

A form's or a tool's own count field takes a typed fraction as the whole
number under it, with no word said. `count_field`
(`crates/viewer/src/widgets.rs`) hands `egui::DragValue` an integer, and
the widget writes the typed number to it with `as`. It has four callers:

- the copy of a pattern to read, and the member to read
  (`crates/viewer/src/pane/create.rs`);
- which crossing a trace runs to (`trace_gesture_ui`, the same file);
- how many arcs a circle is split into (`crates/viewer/src/widgets.rs`).

The fields that write a value of the document refuse it
(`props::number_fault`). These do not go through them: they hold a draft,
follow the text as it is typed, and clamp to a range, also with no word.

## What is owed

The same answer as a document's count gives: the fraction refused in
words, and the text left in its field.

## Closed (2026-12-24)

PR 10235. A count typed in a form is read by the parser and the slot rule that a document's count uses: the fraction is refused in words and stays in its field, and no form commits over it.
