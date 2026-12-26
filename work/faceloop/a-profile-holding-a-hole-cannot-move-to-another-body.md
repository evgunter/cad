---
id: a-profile-holding-a-hole-cannot-move-to-another-body
kind: issue
title: A profile that holds a hole of its face cannot be moved to a face of another body without losing the hole's step
status: open
priority: P2
cost: M
opened: 2026-12-26
---

Found while building `a-profile-on-a-face-holds-that-faces-outline-or-a-hole`.
A profile drawn on a face's chart that holds a hole of the face
(`LoopEntry::OfFace(FaceLoop::Hole { edge })`) reads one body twice: the
chart's face selects in it, and so does the hole's edge. The edit doors ask
on every arm that the two agree (`Doc::face_loop_fault`,
`crates/editor-core/src/face_loop.rs`), and the two are written by two edits,
`DocEdit::SetDrawnOn` and `DocEdit::SetProgram`. So whichever goes first is
refused as `FaceLoopFault::OtherBody`. The way round is to drop the hole, move
the profile and write the hole again, which mints another step, so every wall
off the hole is renamed.

It does not meet the everyday edit. A profile drawn on a placement's copy
reads the copy, and a cut that takes the copy's source over
(`Recording::take_over`) moves neither read. It is met where a chart reads an
operation's own output, or where the profile is to go to another part.

Traced faces have the same shape and no such trouble: `SetDrawnOn` writes them
beside the frame, since they must share its space.

**Done when** one edit moves the frame and the holes' edges together, the
hole's step is kept, and the walls off it whose edges both bodies hold keep
their names. The edit is recorded and replayed, so its form is the thing to
choose: the holes' edges beside `SetDrawnOn`'s faces, or the frame beside
`SetProgram`'s loops.
