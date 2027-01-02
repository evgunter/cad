---
id: a-traced-face-is-hard-to-change
kind: issue
title: on a profile that traces a face, it is not clear how to trace another
status: open
opened: 2026-12-29
priority: P1
cost: M
---

## Finding (Ev, in chat, 2026-12-29)

"when making a profile on a face, if you trace an edge, it's not clear
how to change it to a new edge".

## What the code does today

Read from the code, not tried in the app.

**While the form is open** (`trace_rows`,
`crates/viewer/src/pane/create.rs:3323`): click another face, then press
`use the picked face` on the `trace (optional)` row again. Nothing says
so.

- The button reads the same with a face held as with none, and beside it
  stands only `trace nothing`.
- A click on a face goes to the face drawn on, not to the trace, until
  the button is pressed (`latch_trace`, `crates/viewer/src/onface.rs:221`).
  So on the way to another trace the profile seems to move to the wrong
  face.
- What is traced is a **face**: the profile starts along the line where
  that face crosses the one drawn on. A person sees that line as an
  edge, and with an edge picked the button is grey: "click a face in the
  viewport first".

**Once the profile is made**: select it, open the *reads* fold in
Properties, which starts closed, and press the re-pick button on the row
`traced face 1` (`relations_ui`, `crates/viewer/src/pane/properties.rs:402`,
over `OperandSlot::Traced`).

- The profile's editor, where a person looks, says "until it leaves
  traced face 0" (`trace_target_words`, `crates/viewer/src/sketch.rs:894`)
  with nothing there to change the face. It counts from 0 where the fold
  counts from 1.

## Done when

- With a trace held, the form's row says how to change it, and a click
  meant for the trace does not move the profile to that face.
- An edge of the face drawn on can be picked for the trace: it means the
  other face at that edge. Where that is not one face, it says so.
- The profile's step that runs to a trace names the face as the rest of
  the app does, and has a button there that changes it.
- What the trace's steps mean on the new face (which crossing, which
  way) is shown before it is committed, as in the form.
