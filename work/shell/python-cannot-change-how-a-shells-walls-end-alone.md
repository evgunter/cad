---
id: python-cannot-change-how-a-shells-walls-end-alone
kind: issue
title: Python cannot change how a shell's walls end without restating the faces that it opens
status: open
opened: 2026-12-29
priority: P3
cost: E
---

## Finding

`DocEdit.set_shell_open` (`crates/pncad-py/src/py/doc.rs`) takes the body
and every opened face again, and makes a new selection of them. A script
that wants only another mode has to hold the faces already: a loaded
shell's faces and its mode cannot be read back.

The GUI has an operation for it. `DocSession::opening_mode_edit`
(`crates/viewer/src/session.rs`) looks up the variable that the shell reads
its faces by, and writes `DocEdit::SetShellOpen` with that variable and the
new mode. It lives in the viewer's session, which Python does not reach, and
a `DocEdit` in Python is made with no document to look the variable up in.
So the lookup would first move to `editor-core`.

The recipe has two ways to write a shell's opened faces: `SetParam` at the
open slot, which keeps the mode and cannot reach a closed shell, and
`SetShellOpen`, which writes everything. An edit of the mode alone would let
a change of mode stop restating faces that it does not mean to touch.

It matters once a second mode is built
(`work/shell/a-wall-does-not-end-square-at-an-opening.md`).
