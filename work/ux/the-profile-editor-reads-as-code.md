---
id: the-profile-editor-reads-as-code
kind: issue
title: the profile editor shows each step as three rows of identifiers and unlabelled controls
status: closed
opened: 2026-12-10
priority: P1
cost: M
branch: ux/profile-rows
closed: 2026-12-14
pr: 9161
---

## Finding

Ev: some things are "representable but very unergonomic to make". The
path loop editor (`crates/viewer/src/pane/profile.rs`) for a 4-step
square fills the rest of the pane:

```
0 [×][⬆][⬇][+] [at        ▾]
[x = 0] [y = 0] [m ▾]
range [x] [y]  name [x] [y]
1 [×][⬆][⬇][+] [line_to   ▾]
[point ▾] [x = 0.01] [y = 0] [m ▾]
range [x] [y]  name [x] [y]
...
```

- The verbs are the API's identifiers: `at`, `line_to`,
  `continue_to`, `arc_to`, `tangent_arc_to`, `arc_onto`, `far_end_to`,
  … (eleven-plus, in the menu with no description beside them).
- Every step has a `range x y name x y` row, which reads as noise
  until you know it means "give this coordinate a range / a variable
  name".
- The row controls are glyphs with tooltips only; the leading `0`,
  `1`, … are step numbers that nothing in the viewport echoes.
- A unit picker per row.

## The design

The path stays the list of steps the author wrote (the document stores
it that way); the rows follow the value-row rule of
`work/ux/the-properties-pane-buries-the-selection.md`, so a step is one
row:

```
⠿ 0  start at  [0 mm] [0 mm]
⠿ 1  line to   [10 mm] [0 mm]
⠿ 2  line to   [10 mm] [10 mm]  = w
...
```

- **Verbs are a person's phrases, held by the viewer.** One exhaustive
  `match` on `profile::Verb` in the viewer gives each verb its phrase:
  "start at", "line to", "fillet corner". A new verb therefore does not
  compile until it has a phrase. The menu, the rows and the viewer's
  refusals read that one match, and the menu shows each verb's sentence
  (`Verb::meaning`, `crates/profile/src/path/program.rs:716`) beside it.
  The sentence stays in the kernel, because it also heads the variant's
  rustdoc. The kernel keeps no GUI-only word (Ev, PR 8950: nothing
  GUI-only in the kernel unless the kernel would plausibly want it). Its
  refusals speak method names, so the display words now in
  `transition_table!` (e.g. `FarEndTo`'s "to (far end)", line 1889) go
  back to what the kernel needs. This subsumes VNEWS's
  `viewer-preview-names-a-verb-by-its-variant-identifier` and
  `a-path-verb-says-nothing-about-itself-on-hover`.
- **One handle per row** (`⠿`) in place of `× ⬆ ⬇ +`: dragging it
  moves the step; clicking it opens insert after, remove, and each
  field's doors ("name x…", "range y…"). Right-click on a field opens
  that field's doors directly. A used door shows its state on the row;
  an unused one draws nothing.
- **Step numbers are drawn at the vertices** in the viewport, and the
  row is lit when its segment is
  (`clicking-a-profile-segment-does-not-open-its-step`).
- **One unit row**: the editor's `written in` row says what a bare
  number typed here is read as, and there is no per-step unit picker.
  A value written in another unit shows that unit in its field; no
  loop unit is stored, since the document records each value's unit.

Drawing a path by clicking in the viewport makes the same edits, later.
The parked vseam row on repeated loops is adjacent.
