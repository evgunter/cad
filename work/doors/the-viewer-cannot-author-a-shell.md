---
id: the-viewer-cannot-author-a-shell
kind: issue
title: viewer: a shell (Node::Shell) has no create path; it needs a body and an ordered set of its faces
status: closed
opened: 2026-12-04
priority: P1
cost: H
parent: the-viewer-cannot-author-a-loft-tube-shell-or-sweep
closed: 2026-12-04
pr: 8234
branch: doors/create-shell
---


Split off `the-viewer-cannot-author-a-loft-tube-shell-or-sweep` (2026-12-04).

**The node.** `Node::Shell { thickness, open }`
(`crates/editor-core/src/node.rs`, `Node::Shell`), built by
`Node::shell(target, thickness, open)`: the body hollowed to a wall of
`thickness`, the faces of one `Faces` selection opened into rims, in
designation order (a chart's rim is its first designated face). An
empty selection is the sealed hollow, not a refusal. Bound in Python as
`Node.shell` (`crates/pncad-py/src/py/doc.rs`, `fn shell`).

**Inputs.**
- One body (a `BodyRead`).
- An ORDERED set of that body's faces, by stable name. The viewer can
  pick a face, but holds no multi-pick of faces: the blend tool
  (`crates/viewer/src/blend.rs`, `BlendTool`) is the nearest shape, a
  body and an open-ended set of its EDGES.
- `thickness` (`SlotId::ShellThickness`, Length): a slot, edited
  afterwards.

The selection freezes as a fillet's does (#217): `DocEdit::Rebind` can
swap or shrink it and nothing grows it, so the faces must be chosen at
the create gesture rather than edited in afterwards.

**What is missing.** Viewer only, no editor-core work: a face-set tool
(the blend tool's shape over faces), a `SessionOp` committing one
`InsertNode` through `Node::shell`, and the takeover rule a fillet
already follows (A10: the shell takes the body's place where it was
seen).

## Closed

2026-12-04, PR 8234 (after 8225). The shell tool
(`ToolKind::Shell`, `shelltool::ShellTool`, under **Reshape a body**)
holds one body and its faces in pick order, which is the order
`Node::Shell` opens them in, and lists them in that order. A face
picked again closes, and picked once more opens last. A face on
another body is refused. A tree pick holds the node whole, for the
sealed hollow. Its commit, `SessionOp::AddShell`, inserts through
`Node::shell` at a millimetre's wall (`shelltool::default_thickness`),
takes over what read the body as a fillet does, and selects the shell,
whose wall is a slot row from there.
- **Residue:** `the-shell-tools-held-faces-are-not-marked-in-the-viewport`
  (the held faces have no viewport mark; the held-face lane is three
  slots).
