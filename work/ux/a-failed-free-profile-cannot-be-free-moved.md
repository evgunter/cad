---
id: a-failed-free-profile-cannot-be-free-moved
kind: issue
title: a failed free profile stands in as its loops but cannot be free-moved on its own
status: open
opened: 2026-12-13
priority: P3
cost: M
---


## Finding

Found by PR 9163's review (`ux/failed-profile-loops`). A free profile
that fails is drawn as the loops it wrote (`sketch::committed`,
`crates/viewer/src/sketch.rs:1978`; the stand-in, `stand_in_drawing`,
`sketch.rs:2619`), but `display::free_move_check`
(`crates/viewer/src/display.rs:798`) refuses a free-move on it:
`probe_key_of` (`display.rs:1122`) answers `Unplaced::Refused`
(`display.rs:1133`) for any node the evaluation gave no value, which
becomes `AdmissionFault::NoSpace` (`display.rs:819`, `display.rs:260`),
so the drawing on screen cannot be moved by itself. A failed profile drawn on a face moves with
that face's space, which works (`profile_draw::a_failed_profile_on_a_face_does_not_refuse_its_spaces_free_move`).

Whether a stand-in's own drawing may be free-moved is open: its
place is the frame its kept loops stand on (`Evaluation::written`,
`crates/editor-core/src/eval/mod.rs:570`), so
admitting it is a change to `probe_key_of` and the free profile's
`FrameKey::Profile`, and the commit door's box reads the stand-in's
arcs already. The refusal's words were made true on 9163 ("did not
evaluate, so it has no place of its own for a free-move to move").
