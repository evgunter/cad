---
id: a-path-ending-on-its-start-does-not-close
kind: issue
title: a path whose last line_to lands exactly on the start does not close, and the fix is hidden in a dropdown no message names
status: closed
opened: 2026-12-11
priority: P1
cost: M
closed: 2026-12-14
pr: 9033
branch: ux/editing
---

## Finding

Driven: path profile whose last row is `line_to` (0,0), the `at` point.
The editor says "loop 0 never closes — it ends with the tip a leg end,
with an incoming tangent, and the last verb has to target the start";
`Revolve` is disabled ("the profile has no loops to revolve"). The fix is
`point ▾` → `Start (close)` on the row; neither message names it. "tip",
"leg end", "incoming tangent" are kernel words; before any verb it reads
"it ends with the tip at the entry, before any verb".

Wanted: a step landing on the start closes the loop (or offers to, in
one click), and the message says what to do in the editor's words.
Sites: `crates/viewer/src/sketch.rs:1428`; option label
`crates/viewer/src/forms.rs:131`.
