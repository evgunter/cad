---
id: the-shell-tools-held-faces-are-not-marked-in-the-viewport
kind: issue
title: viewer: the shell tool's held faces are lit alike, so the picture does not show which was picked first
status: open
opened: 2026-12-04
priority: P3
cost: M
---


Found building `the-viewer-cannot-author-a-shell`. The shell tool
(`crates/viewer/src/shelltool.rs`, `ShellTool`) holds a body and any
number of its faces, but nothing draws which faces it holds: the
selection lights the last face clicked and no other, and the panel
says only a count (`pane::create::shell_tool_ui`, "N faces to open on
…"). The blend tool's held edges have a lane of their own
(`crates/viewer/src/blend.rs`, `BlendTool::held_edges`, drawn as
`marks::HeldEdges`; `app.rs`,
`the_blend_tools_held_edges_are_drawn_in_the_held_lane`). The face
lane that exists is a fixed three slots (`crates/viewer/src/marks.rs`,
`HELD_FACES = 3`, `Highlight::held`), sized for the mate tool's pair
and a form's latch, so a list of faces does not fit it.

So a person opening several faces cannot see which they have picked,
and a face picked again (which closes it) looks the same as a face
picked for the first time. What is wanted is a held-faces mark as
open-ended as the held-edges one, fed from the shell tool's list.

**The mark should show the order too.** The shell opens its faces in
designation order (a chart's rim is its first designated face), and
the pick order is that order, so a mark that lit the held faces alike
would still hide what the commit depends on. The panel lists the faces
numbered (`ShellTool::line`). The viewport's mark should carry the
same numbering, or some other way to tell the first face from the
rest.

## What is left (2026-12-24, tracker clean-up; P2 to P3)

The held faces are marked now, however many: while a tool holds a list of faces, the scene's focus lights the whole list (`ViewerApp`'s scene pass in `crates/viewer/src/app.rs`, which reads `Tools::faces`). The order is what the picture still does not show. The panel lists the faces numbered, so nothing the commit depends on is hidden, which is why this is no longer P2.
