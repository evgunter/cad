---
id: a-profile-has-no-free-move
kind: issue
title: viewer: a profile cannot be free-moved, so one drawn on the origin hides under whatever sits there
status: closed
opened: 2026-11-22
priority: P1
cost: M
closed: 2026-11-30
branch: vgeom/free-profile-frame
---

**Ev reported this** (in chat, 2026-11-22): "it'd be cool to have 'free move' for profiles so that they can be visible even if something's on the origin".

Free move is display-only, a per-space frame (`crates/viewer/src/display.rs:1373` `free_move_of(space)`; `crates/viewer/src/session/op.rs:444-499` Begin/Preview/CommitFreeMove). Before PR 7771 it was offered only to a body (citations as of then): `display.rs:607-632` (`free_move_check`) goes through `body_check` (`display.rs:478-488`, `world::builds_a_body` at `crates/viewer/src/world.rs:263-268`), and `crates/viewer/src/pane/properties.rs:636` returns before the free-move probe (`properties.rs:1803-1843`) for anything else.

A profile reads no frame (`op.rs:609-610`). Its outline is drawn on `profile.validated.plane()` (`crates/viewer/src/sketch.rs:2010-2046`), which defaults to xy (`sketch.rs:926-928`), by `crates/viewer/src/pane/viewport.rs:290-304` (`push_committed`) and `:1442-1454` (`committed_lane`) with no `DisplayView`. The pick index builds its outlines unframed too (`crates/viewer/src/pickindex.rs:1422`). So a display offset has to move both the drawing and the picks, or a moved outline stops being pickable where it is drawn.

This pairs with `a-profile-has-no-display-toggle`: both need committed profile outlines to go through the display state. No kernel work is needed. `display.rs` is shared with CHROME, OFFER and VNEWS.

## Weighed (2026-11-25)

PR 7771 (`vgeom/profile-display`) moves a profile drawn on a frame with
its space; a free profile (drawn on no frame, the case reported) refuses
`InNoSpace`, because DI5 keys a frame by a space and a free profile has
none. Two designers agreed: a free profile gets a frame of its own,
keyed by the profile node, and DI5 is widened from "the space it was
drawn for" to "the picture it was drawn for". Put to Ev on the
`vgeom/ev-free-profile-frame` PR; the code waits for the ruling and
builds on PR 7771.

## Ruled (2026-11-30)

Ev approved DI5's widening on PR 7773 ("sounds good!"): a free-move
frame belongs to the picture it was drawn for, a shown space or a free
profile, keyed by that space or that profile node. The row is now a
build: a free profile gets a frame of its own (no witness in the saved
layout; dropped when the node is deleted or undone past, or when an
edit draws it on a frame), and `AdmissionFault::InNoSpace` retires.

## Closed (2026-11-30)

`vgeom/free-profile-frame`. Free-move frames are keyed by `display::FrameKey`, a shown space or a free profile node (`world::is_free_profile`: a profile in no space), and the held frames, the gesture, `frame_check` and its one standing rule (`frame_standing`), the prune, the view and the saved layout all key by it. A pick on a free profile opens the probe on the profile itself and moves its outline alone; a profile drawn on a frame still moves its space; the world is still refused. Draw and pick read the profile's frame through `DisplayView::outline`, and the edit preview through the same map (`DisplayView::outline_map`), which fixes the frame half of `an-edited-profile-in-a-moved-space-is-previewed-where-it-stood`. The frame is dropped, said, when the node is deleted or undone past (`NoSuchNode`) or is drawn on a frame in a space (`AdmissionFault::DrawnOnAFrame`). No edit door reaches that last case today: a profile's frame is fixed at its insert (`EditProfile` writes loops only), so it is held by a test of the rule and of a restore rather than of an edit. A saved profile frame carries no witness and is restored while the node is live and a free profile. `AdmissionFault::InNoSpace` retired. Ev's PR 7793 ruling (DI5: nothing is free-moved outside the session box) is built in the same PR: a preview past the box is refused `DisplayFault::PastSessionBox`. Residue: `a-frame-written-without-a-gesture-is-not-asked-the-session-box`.

