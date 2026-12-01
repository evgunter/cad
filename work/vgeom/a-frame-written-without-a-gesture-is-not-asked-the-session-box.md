---
id: a-frame-written-without-a-gesture-is-not-asked-the-session-box
kind: issue
title: viewer: a held display frame is not asked the session box after it is written (an edit after the commit, Add part, a saved layout)
status: open
opened: 2026-11-30
priority: P2
cost: E
---

Found building `vgeom/free-profile-frame` (the row `a-profile-has-no-free-move`, with Ev's PR 7793 ruling folded in: IDENTITY DI5, "Nothing is free-moved outside the session box").

The free-move gesture asks the session box of the picture under every previewed frame and again at its commit (`display::DisplayState::preview_free_move`, `display::DisplayState::commit_free_move`, `display::box_check`; refused `DisplayFault::PastSessionBox`). A frame once held is never asked again:

- **An edit after the commit.** A committed frame stays while its picture stands (`display::frame_standing`), and the prune asks nothing of the box. An edit that grows the picture under it — `SessionOp::SetSlot` on the moved extrude's distance, the edit the review of PR 7921 reproduced mid-gesture on the `outline_display` bench (`pane::viewport::tests::outline_display::a_commit_after_an_edit_grows_the_picture_past_the_box_is_refused`, the in-flight half, now refused) — leaves the picture drawn past the box with nothing said.
- `DisplayState::place_space`, the frame the "Add part…" gesture writes clear of what is drawn (`pickindex::clear_of_drawn`). A part inserted beside a picture that already reaches near the box edge is placed past it.
- `DisplayState::restore`, a saved layout's frames (`crate::layout`). A layout written by hand, or saved before the ruling, can hold a frame that carries its picture past the box, and is restored as it stands.

None of these is a gesture, so DI5's sentence ("a gesture that would carry a picture past it is refused") does not name them; its reason ("so a moved picture stays where the run's rounding argument holds") does. Done when a held frame is asked `display::box_check` where its picture can change — at a landing's prune, since the box needs the evaluation (`DisplayState::prune` already runs at each landing with one) — and at `place_space` and `restore`, each saying what it drops; or a ruling says the box binds gestures only. P2: a committed frame past the box is the state DI5's ruling forbids, reached by an ordinary edit.

