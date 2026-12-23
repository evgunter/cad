---
id: place-where-shown-has-no-gesture
kind: issue
title: viewer: 'place where shown' has no gesture, and nothing says what mate it authors or what values it asks for
status: open
opened: 2026-12-04
priority: P3
cost: M
design: true
refs: [viewer-free-move-and-place-where-shown-over-a-whole-group]
---

Split out of `viewer-free-move-and-place-where-shown-over-a-whole-group` (closed 2026-12-04, its premise retired). Its free-move and drawn-where-last-shown halves are delivered by the space-keyed display frame (DI5 in `crates/editor-core/IDENTITY.md`; `crates/viewer/src/display.rs`, `FrameKey`, `DisplayState::prune`). What is left is the gesture.

`docs/INTENT-STAGE3-SPEC.md` (§ on unplaced groups becoming loose spaces) says only what the gesture may not do: "A gesture may author a mate ('place where shown', …), but the mate reads poses off geometry and the numbers are values the user supplies; the viewer's display location is never read." Nothing says what it is: which mate it authors between which features, what values it asks for, or how it differs from the placement editor's existing commit into a `Place`'s bundle across two spaces. A gesture named "place where shown" that may not read where it is shown is a design question, so it is weighed first. First ask whether it is needed at all, given that the placement editor already places one space's copy against another.
